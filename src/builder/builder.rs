// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use crate::stages::{StageId, StageInfo};
use crate::topology::DirectedEdge;
use crate::topology::Topology;
use crate::validation::TopologyError;

/// `TopologyBuilder` builds a `Topology` from stages and edges.
pub struct TopologyBuilder {
    stages: Vec<StageInfo>,
    edges: Vec<DirectedEdge>,
    current_stage: Option<StageId>,
}

impl TopologyBuilder {
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            edges: Vec::new(),
            current_stage: None,
        }
    }

    /// `TopologyBuilder::add_stage_with_id` adds a stage with the id `id` and makes it the
    /// current stage. When the builder already has a current stage, it also adds a forward
    /// edge from that stage to the new stage.
    pub fn add_stage_with_id(
        &mut self,
        id: StageId,
        name: Option<String>,
        stage_type: crate::types::StageType,
    ) -> StageId {
        let info = match name {
            Some(n) => StageInfo::new(id, n, stage_type),
            None => StageInfo::auto_named(id, stage_type),
        };

        self.stages.push(info);

        if let Some(from) = self.current_stage {
            self.edges.push(DirectedEdge::new(
                from,
                id,
                crate::topology::EdgeKind::Forward,
            ));
        }

        self.current_stage = Some(id);
        id
    }

    /// `TopologyBuilder::add_stage` calls `TopologyBuilder::add_stage_with_id` with the next id
    /// from a global counter and the stage type `StageType::Transform`.
    pub fn add_stage(&mut self, name: Option<String>) -> StageId {
        use once_cell::sync::Lazy;
        use std::sync::Mutex;

        static COUNTER: Lazy<Mutex<u128>> = Lazy::new(|| Mutex::new(0));
        let mut counter = COUNTER.lock().unwrap();
        *counter += 1;

        let id = StageId::from_bytes((*counter).to_be_bytes());
        self.add_stage_with_id(id, name, crate::types::StageType::Transform)
    }

    /// `TopologyBuilder::add_edge` adds a forward edge from `from` to `to`.
    pub fn add_edge(&mut self, from: StageId, to: StageId) {
        self.edges.push(DirectedEdge::new(
            from,
            to,
            crate::topology::EdgeKind::Forward,
        ));
    }

    /// `TopologyBuilder::add_edge_with_kind` adds an edge of the kind `kind` from `from` to `to`.
    pub fn add_edge_with_kind(
        &mut self,
        from: StageId,
        to: StageId,
        kind: crate::topology::EdgeKind,
    ) {
        self.edges.push(DirectedEdge::new(from, to, kind));
    }

    /// `TopologyBuilder::add_backward_edge` adds a backward edge from `from` to `to`.
    pub fn add_backward_edge(&mut self, from: StageId, to: StageId) {
        self.edges.push(DirectedEdge::new(
            from,
            to,
            crate::topology::EdgeKind::Backward,
        ));
    }

    /// `TopologyBuilder::set_current` sets the current stage to `stage`.
    pub fn set_current(&mut self, stage: StageId) {
        self.current_stage = Some(stage);
    }

    /// `TopologyBuilder::reset_current` leaves the builder with no current stage.
    pub fn reset_current(&mut self) {
        self.current_stage = None;
    }

    /// `TopologyBuilder::build` builds the `Topology` and checks it at `ValidationLevel::Full`.
    pub fn build(self) -> Result<Topology, TopologyError> {
        Topology::new(self.stages, self.edges)
    }

    /// `TopologyBuilder::build_unchecked` builds the `Topology` and checks it only at
    /// `ValidationLevel::Structural`.
    pub fn build_unchecked(self) -> Result<Topology, TopologyError> {
        Topology::new_unvalidated(self.stages, self.edges)
    }
}

impl Default for TopologyBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_chaining() {
        let mut builder = TopologyBuilder::new();

        let s1 = builder.add_stage(Some("stage1".to_string()));
        let s2 = builder.add_stage(Some("stage2".to_string()));
        let s3 = builder.add_stage(Some("stage3".to_string()));

        let topology = builder.build_unchecked().unwrap();

        assert_eq!(topology.downstream_stages(s1), &[s2]);
        assert_eq!(topology.downstream_stages(s2), &[s3]);
        assert_eq!(topology.upstream_stages(s3), &[s2]);
    }

    #[test]
    fn test_builder_fan_in() {
        let mut builder = TopologyBuilder::new();

        let source1 = builder.add_stage(Some("source1".to_string()));
        builder.reset_current();
        let source2 = builder.add_stage(Some("source2".to_string()));
        builder.reset_current();

        let merger = builder.add_stage(Some("merger".to_string()));

        builder.add_edge(source1, merger);
        builder.add_edge(source2, merger);

        let topology = builder.build_unchecked().unwrap();

        let upstream = topology.upstream_stages(merger);
        assert_eq!(upstream.len(), 2);
        assert!(upstream.contains(&source1));
        assert!(upstream.contains(&source2));
    }
}
