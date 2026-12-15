// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use crate::stages::{StageId, StageInfo};
use crate::topology::DirectedEdge;
use crate::types::{BoundarySpec, CompositeBoundaryRef, SccId, StageRole, TopologySubgraphInfo};
use crate::validation::{
    compute_sccs, validate_all_connections, validate_edges_and_structure,
    validate_topology_structure, TopologyError, ValidationResult,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{HashMap, HashSet};

/// `Topology` is the graph of the stages and edges of a flow.
/// A cycle of two or more stages is valid in a topology.
#[derive(Debug, Clone)]
pub struct Topology {
    stages: HashMap<StageId, StageInfo>,
    edges: Vec<DirectedEdge>,

    downstream: HashMap<StageId, HashSet<StageId>>,
    upstream: HashMap<StageId, HashSet<StageId>>,

    stages_in_cycles: HashSet<StageId>,

    scc_members: HashMap<SccId, HashSet<StageId>>,
    stage_to_scc: HashMap<StageId, SccId>,

    flow_name_annotation: Option<String>,
    api_version: Option<String>,
    subgraphs: Vec<TopologySubgraphInfo>,
}

/// `ValidationLevel` is a level of checks for `Topology::validate_with_level`.
/// Each level includes the checks of the level before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationLevel {
    /// At the `Structural` level, validation checks edge endpoints, duplicate edges, self-cycles,
    /// disconnected stages, composite boundaries, and the ports and middleware information of
    /// each stage.
    Structural,
    /// At the `Semantic` level, validation also checks each edge against the connection rules for
    /// `StageRole` and `EdgeKind`.
    Semantic,
    /// At the `Full` level, validation also checks that the topology has a source and a sink.
    /// It also checks that each stage is on a path from a source to a sink.
    Full,
}

impl Topology {
    /// `Topology::new_unvalidated` builds a topology and checks it only at
    /// `ValidationLevel::Structural`.
    pub fn new_unvalidated(
        stages: Vec<StageInfo>,
        edges: Vec<DirectedEdge>,
    ) -> ValidationResult<Self> {
        let stage_map: HashMap<StageId, StageInfo> =
            stages.into_iter().map(|s| (s.id, s)).collect();

        validate_edges_and_structure(&stage_map, &edges)?;

        let mut downstream: HashMap<StageId, HashSet<StageId>> = HashMap::new();
        let mut upstream: HashMap<StageId, HashSet<StageId>> = HashMap::new();

        for edge in &edges {
            downstream.entry(edge.from).or_default().insert(edge.to);
            upstream.entry(edge.to).or_default().insert(edge.from);
        }

        let mut stage_to_scc = HashMap::new();
        let mut scc_members: HashMap<SccId, HashSet<StageId>> = HashMap::new();

        for scc in compute_sccs(&stage_map, &downstream) {
            if scc.len() <= 1 {
                continue;
            }
            let min_stage = scc.iter().copied().min().expect("non-empty SCC");
            let scc_id = SccId::from_bytes(min_stage.to_bytes());
            for stage_id in &scc {
                stage_to_scc.insert(*stage_id, scc_id);
            }
            scc_members.insert(scc_id, scc);
        }
        let stages_in_cycles = stage_to_scc.keys().copied().collect();

        Ok(Self {
            stages: stage_map,
            edges,
            downstream,
            upstream,
            stages_in_cycles,
            scc_members,
            stage_to_scc,
            flow_name_annotation: None,
            api_version: None,
            subgraphs: Vec::new(),
        })
    }

    /// `Topology::new` builds a topology and checks it at `ValidationLevel::Full`.
    pub fn new(stages: Vec<StageInfo>, edges: Vec<DirectedEdge>) -> Result<Self, TopologyError> {
        let topo = Self::new_unvalidated(stages, edges)?;
        topo.validate_with_level(ValidationLevel::Full)?;
        Ok(topo)
    }

    /// `Topology::validate_with_level` checks the topology at `level`, and returns the first error
    /// that it finds.
    pub fn validate_with_level(&self, level: ValidationLevel) -> Result<(), TopologyError> {
        match level {
            ValidationLevel::Structural => {
                validate_edges_and_structure(&self.stages, &self.edges)?;
                self.validate_composite_boundaries()
            }
            ValidationLevel::Semantic => {
                validate_edges_and_structure(&self.stages, &self.edges)?;
                self.validate_composite_boundaries()?;
                validate_all_connections(&self.stages, &self.edges)
            }
            ValidationLevel::Full => {
                self.validate_with_level(ValidationLevel::Semantic)?;
                validate_topology_structure(&self.stages, &self.downstream)
            }
        }
    }

    /// `Topology::validate_semantics` checks the topology at `ValidationLevel::Full`, and returns
    /// the first error that it finds.
    pub fn validate_semantics(&self) -> Result<(), TopologyError> {
        self.validate_with_level(ValidationLevel::Full)
    }

    /// `Topology::validate_composite_boundaries` checks the inputs and outputs of each composite
    /// against the edges of the topology. An edge into a composite must have one of its inputs in
    /// `to_input`. An edge out of a composite must have one of its outputs in `from_output`. The
    /// member stage of that input or output must be the end of the edge inside the composite. No
    /// two inputs of a composite have the same payload event type, and no two outputs have the
    /// same payload event type.
    pub fn validate_composite_boundaries(&self) -> Result<(), TopologyError> {
        if self.subgraphs.is_empty() {
            return Ok(());
        }

        for subgraph in &self.subgraphs {
            let members: HashSet<StageId> = subgraph.member_stage_ids.iter().copied().collect();
            let mut by_name: HashMap<&str, (BoundarySide, &BoundarySpec)> = HashMap::new();
            let mut payload_owner: HashMap<(BoundarySide, &str), &str> = HashMap::new();
            let declared = subgraph
                .inputs
                .iter()
                .map(|spec| (BoundarySide::Input, spec))
                .chain(
                    subgraph
                        .outputs
                        .iter()
                        .map(|spec| (BoundarySide::Output, spec)),
                );

            for (side, spec) in declared {
                if !members.contains(&spec.member_stage_id) {
                    return Err(TopologyError::InvalidCompositeBoundary {
                        composite: subgraph.subgraph_id.clone(),
                        reason: format!(
                            "{} '{}' names stage {}, which is not a member",
                            side.word(),
                            spec.name,
                            spec.member_stage_id
                        ),
                    });
                }
                if by_name.insert(spec.name.as_str(), (side, spec)).is_some() {
                    return Err(TopologyError::InvalidCompositeBoundary {
                        composite: subgraph.subgraph_id.clone(),
                        reason: format!("duplicate input or output name '{}'", spec.name),
                    });
                }
                for payload in &spec.payload_event_types {
                    if let Some(first) =
                        payload_owner.insert((side, payload.as_str()), spec.name.as_str())
                    {
                        return Err(TopologyError::InvalidCompositeBoundary {
                            composite: subgraph.subgraph_id.clone(),
                            reason: format!(
                                "payload event type '{payload}' is owned by both {}s '{first}' and '{}'",
                                side.word(),
                                spec.name
                            ),
                        });
                    }
                }
            }

            for edge in &self.edges {
                let in_subgraph =
                    |boundary: &&CompositeBoundaryRef| boundary.subgraph_id == subgraph.subgraph_id;
                let output = edge.from_output.as_ref().filter(in_subgraph);
                let input = edge.to_input.as_ref().filter(in_subgraph);
                let named = match (output, input) {
                    (Some(_), Some(_)) => {
                        return Err(TopologyError::InvalidCompositeBoundary {
                            composite: subgraph.subgraph_id.clone(),
                            reason: format!(
                                "edge {} -> {} names more than one input or output of the same composite",
                                edge.from, edge.to
                            ),
                        });
                    }
                    (Some(output), None) => Some((BoundarySide::Output, output)),
                    (None, Some(input)) => Some((BoundarySide::Input, input)),
                    (None, None) => None,
                };

                let from_member = members.contains(&edge.from);
                let to_member = members.contains(&edge.to);
                let Some((side, boundary)) = named else {
                    if from_member != to_member {
                        return Err(TopologyError::InvalidCompositeBoundary {
                            composite: subgraph.subgraph_id.clone(),
                            reason: format!(
                                "crossing edge {} -> {} names no input or output",
                                edge.from, edge.to
                            ),
                        });
                    }
                    continue;
                };

                let spec = match by_name.get(boundary.name.as_str()).copied() {
                    Some((declared, spec)) if declared == side => spec,
                    _ => {
                        return Err(TopologyError::InvalidCompositeBoundary {
                            composite: subgraph.subgraph_id.clone(),
                            reason: format!(
                                "edge {} -> {} names {} '{}', which the composite does not declare",
                                edge.from,
                                edge.to,
                                side.word(),
                                boundary.name
                            ),
                        });
                    }
                };

                let endpoints_match = match side {
                    BoundarySide::Input => {
                        edge.to == spec.member_stage_id && !from_member && to_member
                    }
                    BoundarySide::Output => {
                        edge.from == spec.member_stage_id && from_member && !to_member
                    }
                };
                if !endpoints_match {
                    return Err(TopologyError::InvalidCompositeBoundary {
                        composite: subgraph.subgraph_id.clone(),
                        reason: format!(
                            "edge {} -> {} does not cross {} '{}' at member {}",
                            edge.from,
                            edge.to,
                            side.word(),
                            spec.name,
                            spec.member_stage_id
                        ),
                    });
                }
            }
        }

        for edge in &self.edges {
            for boundary in edge.from_output.iter().chain(edge.to_input.iter()) {
                if !self
                    .subgraphs
                    .iter()
                    .any(|subgraph| subgraph.subgraph_id == boundary.subgraph_id)
                {
                    return Err(TopologyError::InvalidCompositeBoundary {
                        composite: boundary.subgraph_id.clone(),
                        reason: format!(
                            "edge {} -> {} references an unknown composite",
                            edge.from, edge.to
                        ),
                    });
                }
            }
        }

        Ok(())
    }

    /// `Topology::upstream_stages` returns the stages that have an edge to `stage`.
    pub fn upstream_stages(&self, stage: StageId) -> Vec<StageId> {
        self.upstream
            .get(&stage)
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    /// `Topology::downstream_stages` returns the stages that have an edge from `stage`.
    pub fn downstream_stages(&self, stage: StageId) -> Vec<StageId> {
        self.downstream
            .get(&stage)
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    /// `Topology::stage_name` returns the name of a stage, or `None` when the topology has no
    /// such stage.
    pub fn stage_name(&self, stage: StageId) -> Option<&str> {
        self.stages.get(&stage).map(|info| info.name.as_str())
    }

    /// `Topology::stage_info` returns the `StageInfo` of a stage, or `None` when the topology has
    /// no such stage.
    pub fn stage_info(&self, stage: StageId) -> Option<&StageInfo> {
        self.stages.get(&stage)
    }

    /// `Topology::stages` returns the `StageInfo` of each stage in the topology.
    pub fn stages(&self) -> impl Iterator<Item = &StageInfo> {
        self.stages.values()
    }

    /// `Topology::edges` returns the edges of the topology.
    pub fn edges(&self) -> &[DirectedEdge] {
        &self.edges
    }

    /// `Topology::is_empty` returns `true` when the topology has no stages.
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// `Topology::num_stages` returns the number of stages in the topology.
    pub fn num_stages(&self) -> usize {
        self.stages.len()
    }

    /// `Topology::source_stages` returns the stages that have no upstream stage.
    pub fn source_stages(&self) -> Vec<StageId> {
        self.stages
            .keys()
            .filter(|&id| self.upstream_stages(*id).is_empty())
            .copied()
            .collect()
    }

    /// `Topology::sink_stages` returns the stages that have no downstream stage.
    pub fn sink_stages(&self) -> Vec<StageId> {
        self.stages
            .keys()
            .filter(|&id| self.downstream_stages(*id).is_empty())
            .copied()
            .collect()
    }

    /// `Topology::semantic_source_stages` returns the stages whose `StageType` has the role
    /// `StageRole::Producer`.
    pub fn semantic_source_stages(&self) -> Vec<StageId> {
        self.stages
            .iter()
            .filter(|(_, info)| matches!(info.stage_type.role(), StageRole::Producer))
            .map(|(id, _)| *id)
            .collect()
    }

    /// `Topology::semantic_sink_stages` returns the stages whose `StageType` has the role
    /// `StageRole::Consumer`.
    pub fn semantic_sink_stages(&self) -> Vec<StageId> {
        self.stages
            .iter()
            .filter(|(_, info)| matches!(info.stage_type.role(), StageRole::Consumer))
            .map(|(id, _)| *id)
            .collect()
    }

    /// `Topology::flow_name` returns the name that `Topology::with_flow_name` sets. Without that
    /// name, it returns `<stage>_flow` for the only stage that `Topology::source_stages` returns,
    /// or `multi_source_flow` when there is not exactly one.
    pub fn flow_name(&self) -> String {
        if let Some(name) = &self.flow_name_annotation {
            return name.clone();
        }
        let sources = self.source_stages();
        if sources.len() == 1 {
            if let Some(stage_info) = self.stages.get(&sources[0]) {
                return format!("{}_flow", stage_info.name);
            }
        }
        "multi_source_flow".to_string()
    }

    /// `Topology::flow_name_annotation` returns the name that `Topology::with_flow_name` sets, or
    /// `None` when the topology has no such name.
    pub fn flow_name_annotation(&self) -> Option<&str> {
        self.flow_name_annotation.as_deref()
    }

    /// `Topology::api_version` returns the API version that `Topology::with_api_version` sets, or
    /// `None` when the topology has no API version.
    pub fn api_version(&self) -> Option<&str> {
        self.api_version.as_deref()
    }

    /// `Topology::subgraphs` returns the subgraphs of the topology.
    pub fn subgraphs(&self) -> &[TopologySubgraphInfo] {
        &self.subgraphs
    }

    /// `Topology::with_flow_name` sets the name of the flow.
    pub fn with_flow_name(mut self, name: impl Into<String>) -> Self {
        self.flow_name_annotation = Some(name.into());
        self
    }

    /// `Topology::with_api_version` sets the API version of the topology.
    pub fn with_api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = Some(version.into());
        self
    }

    /// `Topology::with_subgraphs` sets the subgraphs of the topology. It does not check them.
    pub fn with_subgraphs(mut self, subgraphs: Vec<TopologySubgraphInfo>) -> Self {
        self.subgraphs = subgraphs;
        self
    }

    /// `Topology::populate_derived_stage_annotations` sets `is_cycle_member` and `role` in the
    /// `StageInfo` of each stage, from the cycles of the topology and the `StageType` of the stage.
    /// It overwrites earlier values.
    pub fn populate_derived_stage_annotations(mut self) -> Self {
        let cycle_members: HashSet<StageId> = self.stages_in_cycles.iter().copied().collect();
        for (id, info) in self.stages.iter_mut() {
            info.is_cycle_member = Some(cycle_members.contains(id));
            info.role = Some(info.stage_type.role());
        }
        self
    }

    /// `Topology::replace_stage_info` stores `info` under its id and returns the earlier
    /// `StageInfo` with that id, or `None`. It first checks the ports, the middleware information
    /// and the attachment keys of all stages, and changes nothing when a check fails.
    pub fn replace_stage_info(&mut self, info: StageInfo) -> ValidationResult<Option<StageInfo>> {
        crate::validation::validate_stage_annotations(
            self.stages
                .values()
                .filter(|stage| stage.id != info.id)
                .chain(std::iter::once(&info)),
        )?;
        Ok(self.stages.insert(info.id, info))
    }

    /// `Topology::derive_edge_typings` sets the `typing` of each forward edge that has none, from
    /// the `typing` and `join_metadata` of its two stages. For an edge from a catalog source of a
    /// join, it uses the `reference_type` of the join. For an edge from a stream source, it uses
    /// the `stream_type` of the join.
    pub fn derive_edge_typings(mut self) -> Self {
        use crate::types::typing::{
            EdgeTypingInfo, EdgeTypingLabelSource, EdgeTypingRole, TypeHintInfo,
        };
        use crate::types::StageType;

        let forward_upstream_count: HashMap<StageId, usize> = self
            .edges
            .iter()
            .filter(|e| e.kind == crate::topology::EdgeKind::Forward)
            .fold(HashMap::new(), |mut acc, e| {
                *acc.entry(e.to).or_insert(0) += 1;
                acc
            });

        for edge in self.edges.iter_mut() {
            if edge.typing.is_some() {
                continue;
            }
            if edge.kind != crate::topology::EdgeKind::Forward {
                continue;
            }

            let upstream = self.stages.get(&edge.from);
            let downstream = self.stages.get(&edge.to);
            let Some(downstream) = downstream else {
                edge.typing = None;
                continue;
            };

            if downstream.stage_type == StageType::Join {
                if let (Some(meta), Some(typing)) = (
                    downstream.join_metadata.as_ref(),
                    downstream.typing.as_ref(),
                ) {
                    edge.typing = if meta.catalog_source_ids.contains(&edge.from) {
                        edge_typing_from_hint(
                            EdgeTypingRole::Reference,
                            EdgeTypingLabelSource::DownstreamReferenceType,
                            &typing.reference_type,
                        )
                    } else if meta.stream_source_ids.contains(&edge.from) {
                        edge_typing_from_hint(
                            EdgeTypingRole::Stream,
                            EdgeTypingLabelSource::DownstreamStreamType,
                            &typing.stream_type,
                        )
                    } else {
                        None
                    };
                } else {
                    edge.typing = None;
                }
                continue;
            }

            if let Some(upstream_typing) = upstream.and_then(|s| s.typing.as_ref()) {
                if let Some(typing) = edge_typing_from_hint(
                    EdgeTypingRole::Input,
                    EdgeTypingLabelSource::UpstreamOutputType,
                    &upstream_typing.output_type,
                ) {
                    edge.typing = Some(typing);
                    continue;
                }
            }

            if forward_upstream_count.get(&edge.to).copied().unwrap_or(0) == 1 {
                edge.typing = downstream.typing.as_ref().and_then(|t| {
                    edge_typing_from_hint(
                        EdgeTypingRole::Input,
                        EdgeTypingLabelSource::DownstreamInputType,
                        &t.input_type,
                    )
                });
                continue;
            }

            edge.typing = None;
        }

        fn edge_typing_from_hint(
            role: EdgeTypingRole,
            label_source: EdgeTypingLabelSource,
            payload_type: &TypeHintInfo,
        ) -> Option<EdgeTypingInfo> {
            if matches!(payload_type, TypeHintInfo::Unspecified) {
                return None;
            }
            Some(EdgeTypingInfo::new(
                role,
                label_source,
                payload_type.clone(),
            ))
        }

        self
    }

    /// `Topology::topology_fingerprint` returns a hash of the id, name and `StageType` of each
    /// stage, and of the `from`, `to` and `kind` of each edge. The hash does not depend on the
    /// order of the stages and the edges.
    pub fn topology_fingerprint(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();

        let mut stages: Vec<_> = self.stages.iter().collect();
        stages.sort_unstable_by_key(|(id, _)| id.to_bytes());

        for (id, info) in stages {
            id.to_bytes().hash(&mut hasher);
            info.name.hash(&mut hasher);
            info.stage_type.as_str().hash(&mut hasher);
        }

        let mut edges = self.edges.clone();
        edges.sort_unstable_by_key(|e| (e.from.to_bytes(), e.to.to_bytes()));

        for edge in &edges {
            edge.from.to_bytes().hash(&mut hasher);
            edge.to.to_bytes().hash(&mut hasher);
            std::mem::discriminant(&edge.kind).hash(&mut hasher);
        }

        hasher.finish()
    }

    /// `Topology::source_stage_name` returns the name of the only stage that
    /// `Topology::source_stages` returns, or `unknown_source` when there is not exactly one.
    pub fn source_stage_name(&self) -> String {
        let sources = self.source_stages();
        if sources.len() == 1 {
            if let Some(stage_info) = self.stages.get(&sources[0]) {
                return stage_info.name.clone();
            }
        }
        "unknown_source".to_string()
    }

    /// `Topology::sink_stage_name` returns the name of the only stage that
    /// `Topology::sink_stages` returns, or `unknown_sink` when there is not exactly one.
    pub fn sink_stage_name(&self) -> String {
        let sinks = self.sink_stages();
        if sinks.len() == 1 {
            if let Some(stage_info) = self.stages.get(&sinks[0]) {
                return stage_info.name.clone();
            }
        }
        "unknown_sink".to_string()
    }

    /// `Topology::metrics` returns the `TopologyMetrics` of the topology.
    pub fn metrics(&self) -> TopologyMetrics {
        TopologyMetrics {
            num_stages: self.stages.len(),
            num_edges: self.edges.len(),
            num_sources: self.source_stages().len(),
            num_sinks: self.sink_stages().len(),
            max_fan_out: self
                .downstream
                .values()
                .map(|set| set.len())
                .max()
                .unwrap_or(0),
            max_fan_in: self
                .upstream
                .values()
                .map(|set| set.len())
                .max()
                .unwrap_or(0),
            max_depth: self.calculate_max_depth(),
        }
    }

    fn calculate_max_depth(&self) -> usize {
        let mut depths: HashMap<StageId, usize> = HashMap::new();
        let sources = self.source_stages();

        let mut queue = std::collections::VecDeque::new();
        for source in sources {
            queue.push_back((source, 0));
            depths.insert(source, 0);
        }

        let mut max_depth = 0;
        while let Some((stage, depth)) = queue.pop_front() {
            max_depth = max_depth.max(depth);

            for downstream in self.downstream_stages(stage) {
                let new_depth = depth + 1;
                let should_update = depths
                    .get(&downstream)
                    .map(|&d| new_depth > d)
                    .unwrap_or(true);

                if should_update {
                    depths.insert(downstream, new_depth);
                    queue.push_back((downstream, new_depth));
                }
            }
        }

        max_depth
    }

    /// `Topology::has_edge` returns `true` when the topology has an edge from `from` to `to`.
    pub fn has_edge(&self, from: StageId, to: StageId) -> bool {
        self.downstream
            .get(&from)
            .map(|set| set.contains(&to))
            .unwrap_or(false)
    }

    /// `Topology::is_in_cycle` returns `true` when a stage is in a cycle.
    pub fn is_in_cycle(&self, stage_id: StageId) -> bool {
        self.stages_in_cycles.contains(&stage_id)
    }

    /// `Topology::scc_id` returns the `SccId` of the strongly connected component that contains a
    /// stage, or `None` when the stage is in no cycle.
    pub fn scc_id(&self, stage_id: StageId) -> Option<SccId> {
        self.stage_to_scc.get(&stage_id).copied()
    }

    /// `Topology::scc_members` returns the stages of the strongly connected component with the id
    /// `scc_id`, or `None` when the topology has no such component.
    pub fn scc_members(&self, scc_id: SccId) -> Option<&HashSet<StageId>> {
        self.scc_members.get(&scc_id)
    }
}

#[derive(Serialize, Deserialize)]
struct TopologyWire {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    flow_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    api_version: Option<String>,
    stages: Vec<StageInfo>,
    edges: Vec<DirectedEdge>,
    #[serde(default)]
    subgraphs: Vec<TopologySubgraphInfo>,
}

impl Serialize for Topology {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut stages: Vec<_> = self.stages.values().cloned().collect();
        stages.sort_unstable_by_key(|s| s.id.to_bytes());

        let wire = TopologyWire {
            flow_name: self.flow_name_annotation.clone(),
            api_version: self.api_version.clone(),
            stages,
            edges: self.edges.clone(),
            subgraphs: self.subgraphs.clone(),
        };
        wire.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Topology {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = TopologyWire::deserialize(deserializer)?;
        let topology =
            Topology::new_unvalidated(wire.stages, wire.edges).map_err(serde::de::Error::custom)?;
        let topology = topology
            .with_subgraphs(wire.subgraphs)
            .maybe_with_flow_name(wire.flow_name)
            .maybe_with_api_version(wire.api_version);
        topology
            .validate_composite_boundaries()
            .map_err(serde::de::Error::custom)?;
        Ok(topology)
    }
}

impl Topology {
    fn maybe_with_flow_name(mut self, name: Option<String>) -> Self {
        if let Some(name) = name {
            self.flow_name_annotation = Some(name);
        }
        self
    }

    fn maybe_with_api_version(mut self, version: Option<String>) -> Self {
        if let Some(version) = version {
            self.api_version = Some(version);
        }
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum BoundarySide {
    Input,
    Output,
}

impl BoundarySide {
    fn word(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
        }
    }
}

/// `TopologyMetrics` holds the numbers of stages, edges, sources and sinks of a topology, with its
/// largest fan-out, fan-in and depth.
#[derive(Debug, Clone)]
pub struct TopologyMetrics {
    pub num_stages: usize,
    pub num_edges: usize,
    pub num_sources: usize,
    pub num_sinks: usize,
    pub max_fan_out: usize,
    pub max_fan_in: usize,
    pub max_depth: usize,
}

#[cfg(test)]
mod tests {
    use crate::builder::TopologyBuilder;
    use crate::types::SccId;

    #[test]
    fn test_simple_pipeline() {
        let mut builder = TopologyBuilder::new();
        let source = builder.add_stage(Some("source".to_string()));
        let transform = builder.add_stage(Some("transform".to_string()));
        let sink = builder.add_stage(Some("sink".to_string()));

        let topology = builder.build_unchecked().unwrap();

        assert_eq!(topology.num_stages(), 3);
        assert_eq!(topology.upstream_stages(transform), &[source]);
        assert_eq!(topology.downstream_stages(transform), &[sink]);
        assert_eq!(topology.source_stages(), vec![source]);
        assert_eq!(topology.sink_stages(), vec![sink]);
    }

    #[test]
    fn test_fan_out_topology() {
        let mut builder = TopologyBuilder::new();
        let source = builder.add_stage(Some("source".to_string()));

        builder.reset_current();
        let transform1 = builder.add_stage(Some("transform1".to_string()));
        let transform2 = builder.add_stage(Some("transform2".to_string()));

        builder.add_edge(source, transform1);
        builder.add_edge(source, transform2);

        let topology = builder.build_unchecked().unwrap();

        assert_eq!(topology.downstream_stages(source).len(), 2);
        assert!(topology.downstream_stages(source).contains(&transform1));
        assert!(topology.downstream_stages(source).contains(&transform2));
    }

    #[test]
    fn test_self_cycle_rejected() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};
        use crate::validation::TopologyError;

        let stage_id = crate::test_ids::next_stage_id();
        let stage = StageInfo::new(stage_id, "processor", crate::types::StageType::Transform);
        let stages = vec![stage.clone()];

        let edges = vec![DirectedEdge::new(stage.id, stage.id, EdgeKind::Forward)];

        let result = super::Topology::new_unvalidated(stages, edges);
        assert!(result.is_err());

        match result {
            Err(TopologyError::SelfCycle { stage: name }) => {
                assert_eq!(name, "processor");
            }
            _ => panic!("Expected SelfCycle error"),
        }
    }

    #[test]
    fn test_multi_stage_cycle_allowed() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let validator_id = crate::test_ids::next_stage_id();
        let fixer_id = crate::test_ids::next_stage_id();
        let validator = StageInfo::new(
            validator_id,
            "validator",
            crate::types::StageType::Transform,
        );
        let fixer = StageInfo::new(fixer_id, "fixer", crate::types::StageType::Transform);
        let stages = vec![validator.clone(), fixer.clone()];

        let edges = vec![
            DirectedEdge::new(validator.id, fixer.id, EdgeKind::Forward),
            DirectedEdge::new(fixer.id, validator.id, EdgeKind::Backward),
        ];

        let result = super::Topology::new_unvalidated(stages, edges);
        assert!(result.is_ok());

        let topology = result.unwrap();
        assert!(topology.has_edge(validator.id, fixer.id));
        assert!(topology.has_edge(fixer.id, validator.id));

        assert!(topology.is_in_cycle(validator.id));
        assert!(topology.is_in_cycle(fixer.id));
    }

    #[test]
    fn test_scc_cycle_detection() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let a_id = crate::test_ids::next_stage_id();
        let b_id = crate::test_ids::next_stage_id();
        let c_id = crate::test_ids::next_stage_id();
        let d_id = crate::test_ids::next_stage_id();

        let a = StageInfo::new(a_id, "a", crate::types::StageType::Transform);
        let b = StageInfo::new(b_id, "b", crate::types::StageType::Transform);
        let c = StageInfo::new(c_id, "c", crate::types::StageType::Transform);
        let d = StageInfo::new(d_id, "d", crate::types::StageType::Transform);

        let stages = vec![a.clone(), b.clone(), c.clone(), d.clone()];

        let edges = vec![
            DirectedEdge::new(a.id, b.id, EdgeKind::Forward),
            DirectedEdge::new(b.id, c.id, EdgeKind::Forward),
            DirectedEdge::new(c.id, d.id, EdgeKind::Forward),
            DirectedEdge::new(d.id, b.id, EdgeKind::Backward),
        ];

        let result = super::Topology::new_unvalidated(stages, edges);
        assert!(result.is_ok());

        let topology = result.unwrap();

        assert!(!topology.is_in_cycle(a.id));
        assert_eq!(topology.scc_id(a.id), None);

        assert!(topology.is_in_cycle(b.id));
        assert!(topology.is_in_cycle(c.id));
        assert!(topology.is_in_cycle(d.id));

        let scc_id = topology.scc_id(b.id).expect("b should have scc_id");
        assert_eq!(topology.scc_id(c.id), Some(scc_id));
        assert_eq!(topology.scc_id(d.id), Some(scc_id));

        let members = topology
            .scc_members(scc_id)
            .expect("scc_members should exist");
        assert_eq!(members.len(), 3);
        assert!(members.contains(&b.id));
        assert!(members.contains(&c.id));
        assert!(members.contains(&d.id));
    }

    #[test]
    fn test_two_disjoint_sccs_get_distinct_ids() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let src_id = crate::test_ids::next_stage_id();
        let a_id = crate::test_ids::next_stage_id();
        let b_id = crate::test_ids::next_stage_id();
        let c_id = crate::test_ids::next_stage_id();
        let d_id = crate::test_ids::next_stage_id();
        let snk_id = crate::test_ids::next_stage_id();

        let src = StageInfo::new(src_id, "src", crate::types::StageType::FiniteSource);
        let a = StageInfo::new(a_id, "a", crate::types::StageType::Transform);
        let b = StageInfo::new(b_id, "b", crate::types::StageType::Transform);
        let c = StageInfo::new(c_id, "c", crate::types::StageType::Transform);
        let d = StageInfo::new(d_id, "d", crate::types::StageType::Transform);
        let snk = StageInfo::new(snk_id, "snk", crate::types::StageType::Sink);

        let stages = vec![
            src.clone(),
            a.clone(),
            b.clone(),
            c.clone(),
            d.clone(),
            snk.clone(),
        ];

        let edges = vec![
            DirectedEdge::new(src.id, a.id, EdgeKind::Forward),
            DirectedEdge::new(a.id, b.id, EdgeKind::Forward),
            DirectedEdge::new(b.id, a.id, EdgeKind::Backward),
            DirectedEdge::new(b.id, c.id, EdgeKind::Forward),
            DirectedEdge::new(c.id, d.id, EdgeKind::Forward),
            DirectedEdge::new(d.id, c.id, EdgeKind::Backward),
            DirectedEdge::new(d.id, snk.id, EdgeKind::Forward),
        ];

        let topology = super::Topology::new_unvalidated(stages, edges).unwrap();

        assert_eq!(topology.scc_id(src.id), None);
        assert_eq!(topology.scc_id(snk.id), None);

        let scc_ab = topology.scc_id(a.id).expect("a should be in an SCC");
        let scc_cd = topology.scc_id(c.id).expect("c should be in an SCC");
        assert_ne!(scc_ab, scc_cd, "disjoint SCCs must have distinct ids");

        assert_eq!(topology.scc_id(b.id), Some(scc_ab));
        assert_eq!(topology.scc_id(d.id), Some(scc_cd));

        let members_ab = topology.scc_members(scc_ab).unwrap();
        assert_eq!(members_ab.len(), 2);
        assert!(members_ab.contains(&a.id));
        assert!(members_ab.contains(&b.id));
        assert!(!members_ab.contains(&c.id));

        let members_cd = topology.scc_members(scc_cd).unwrap();
        assert_eq!(members_cd.len(), 2);
        assert!(members_cd.contains(&c.id));
        assert!(members_cd.contains(&d.id));
        assert!(!members_cd.contains(&a.id));
    }

    #[test]
    fn test_minimal_two_stage_scc() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let x_id = crate::test_ids::next_stage_id();
        let y_id = crate::test_ids::next_stage_id();

        let x = StageInfo::new(x_id, "x", crate::types::StageType::Transform);
        let y = StageInfo::new(y_id, "y", crate::types::StageType::Transform);

        let edges = vec![
            DirectedEdge::new(x.id, y.id, EdgeKind::Forward),
            DirectedEdge::new(y.id, x.id, EdgeKind::Backward),
        ];

        let topology = super::Topology::new_unvalidated(vec![x.clone(), y.clone()], edges).unwrap();

        let scc_id = topology.scc_id(x.id).expect("x should be in SCC");
        assert_eq!(topology.scc_id(y.id), Some(scc_id));

        let members = topology.scc_members(scc_id).unwrap();
        assert_eq!(members.len(), 2);
        assert!(members.contains(&x.id));
        assert!(members.contains(&y.id));
    }

    #[test]
    fn test_dag_has_no_sccs() {
        let topology = {
            let mut builder = TopologyBuilder::new();
            let _src = builder.add_stage(Some("src".to_string()));
            let _a = builder.add_stage(Some("a".to_string()));
            let _b = builder.add_stage(Some("b".to_string()));
            let _snk = builder.add_stage(Some("snk".to_string()));
            builder.build_unchecked().unwrap()
        };

        for stage in topology.stages() {
            assert!(
                !topology.is_in_cycle(stage.id),
                "stage {:?} should not be in a cycle",
                stage.name
            );
            assert_eq!(
                topology.scc_id(stage.id),
                None,
                "stage {:?} should have no scc_id",
                stage.name
            );
        }

        assert_eq!(
            topology.scc_members(SccId::from_bytes(0u128.to_be_bytes())),
            None
        );
    }

    #[test]
    fn test_scc_id_is_deterministic_across_constructions() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let a_id = crate::test_ids::next_stage_id();
        let b_id = crate::test_ids::next_stage_id();
        let c_id = crate::test_ids::next_stage_id();

        let build = || {
            let a = StageInfo::new(a_id, "a", crate::types::StageType::Transform);
            let b = StageInfo::new(b_id, "b", crate::types::StageType::Transform);
            let c = StageInfo::new(c_id, "c", crate::types::StageType::Transform);

            let edges = vec![
                DirectedEdge::new(a.id, b.id, EdgeKind::Forward),
                DirectedEdge::new(b.id, c.id, EdgeKind::Forward),
                DirectedEdge::new(c.id, a.id, EdgeKind::Backward),
            ];
            super::Topology::new_unvalidated(vec![a, b, c], edges).unwrap()
        };

        let t1 = build();
        let t2 = build();

        assert_eq!(t1.scc_id(a_id), t2.scc_id(a_id));
        assert_eq!(t1.scc_id(b_id), t2.scc_id(b_id));
        assert_eq!(t1.scc_id(c_id), t2.scc_id(c_id));
    }

    #[test]
    fn test_scc_members_out_of_bounds_returns_none() {
        let topology = {
            let mut builder = TopologyBuilder::new();
            let _src = builder.add_stage(Some("src".to_string()));
            let _snk = builder.add_stage(Some("snk".to_string()));
            builder.build_unchecked().unwrap()
        };

        assert_eq!(
            topology.scc_members(SccId::from_bytes(0u128.to_be_bytes())),
            None
        );
        assert_eq!(
            topology.scc_members(SccId::from_bytes(999u128.to_be_bytes())),
            None
        );
        assert_eq!(
            topology.scc_members(SccId::from_bytes(u128::MAX.to_be_bytes())),
            None
        );
    }

    #[test]
    fn test_is_in_cycle_agrees_with_scc_id() {
        use crate::stages::StageInfo;
        use crate::topology::{DirectedEdge, EdgeKind};

        let src_id = crate::test_ids::next_stage_id();
        let entry_id = crate::test_ids::next_stage_id();
        let iter_id = crate::test_ids::next_stage_id();
        let snk_id = crate::test_ids::next_stage_id();

        let src = StageInfo::new(src_id, "src", crate::types::StageType::FiniteSource);
        let entry = StageInfo::new(entry_id, "entry", crate::types::StageType::Transform);
        let iter = StageInfo::new(iter_id, "iter", crate::types::StageType::Transform);
        let snk = StageInfo::new(snk_id, "snk", crate::types::StageType::Sink);

        let stages = vec![src.clone(), entry.clone(), iter.clone(), snk.clone()];
        let edges = vec![
            DirectedEdge::new(src.id, entry.id, EdgeKind::Forward),
            DirectedEdge::new(entry.id, iter.id, EdgeKind::Forward),
            DirectedEdge::new(iter.id, entry.id, EdgeKind::Backward),
            DirectedEdge::new(entry.id, snk.id, EdgeKind::Forward),
        ];

        let topology = super::Topology::new_unvalidated(stages, edges).unwrap();

        for stage in topology.stages() {
            assert_eq!(
                topology.is_in_cycle(stage.id),
                topology.scc_id(stage.id).is_some(),
                "is_in_cycle and scc_id disagree for stage {:?}",
                stage.name
            );
        }

        assert!(!topology.is_in_cycle(src.id));
        assert!(topology.is_in_cycle(entry.id));
        assert!(topology.is_in_cycle(iter.id));
        assert!(!topology.is_in_cycle(snk.id));
    }
}
