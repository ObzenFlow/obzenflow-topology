// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! The `subgraphs` module holds the logical subgraphs of a topology, such as the stages of one
//! composite. Each stage can have a `StageSubgraphMembership`, and the topology holds a
//! `TopologySubgraphInfo` for each subgraph. The identity strings, such as `kind`, `role` and the
//! names of inputs and outputs, are stable identifiers, and a change to one breaks compatibility.

use crate::stages::StageId;
use serde::{Deserialize, Serialize};

fn schema_version_one() -> u32 {
    1
}

fn is_schema_version_one(version: &u32) -> bool {
    *version == 1
}

/// `StageSubgraphMembership` is the membership of one stage in a logical subgraph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StageSubgraphMembership {
    pub subgraph_id: String,
    pub kind: String,
    pub binding: String,
    pub role: String,
    pub order: u16,
    pub is_entry: bool,
    pub is_exit: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
}

impl StageSubgraphMembership {
    /// `StageSubgraphMembership::new` builds a membership with no class.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        subgraph_id: impl Into<String>,
        kind: impl Into<String>,
        binding: impl Into<String>,
        role: impl Into<String>,
        order: u16,
        is_entry: bool,
        is_exit: bool,
    ) -> Self {
        Self {
            subgraph_id: subgraph_id.into(),
            kind: kind.into(),
            binding: binding.into(),
            role: role.into(),
            order,
            is_entry,
            is_exit,
            class: None,
        }
    }

    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }
}

/// `TopologySubgraphInfo` is the record of one logical subgraph in a topology.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TopologySubgraphInfo {
    pub subgraph_id: String,
    pub kind: String,
    pub binding: String,
    pub label: String,
    pub member_stage_ids: Vec<StageId>,
    pub internal_edges: Vec<SubgraphInternalEdge>,
    pub entry_stage_ids: Vec<StageId>,
    pub exit_stage_ids: Vec<StageId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_subgraph_id: Option<String>,
    pub collapsible: bool,
    #[serde(
        default = "schema_version_one",
        skip_serializing_if = "is_schema_version_one"
    )]
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<BoundarySpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<BoundarySpec>,
}

impl TopologySubgraphInfo {
    /// `TopologySubgraphInfo::new` builds an entry with schema version 1 and
    /// no inputs or outputs.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        subgraph_id: impl Into<String>,
        kind: impl Into<String>,
        binding: impl Into<String>,
        label: impl Into<String>,
        member_stage_ids: Vec<StageId>,
        internal_edges: Vec<SubgraphInternalEdge>,
        entry_stage_ids: Vec<StageId>,
        exit_stage_ids: Vec<StageId>,
        collapsible: bool,
    ) -> Self {
        Self {
            subgraph_id: subgraph_id.into(),
            kind: kind.into(),
            binding: binding.into(),
            label: label.into(),
            member_stage_ids,
            internal_edges,
            entry_stage_ids,
            exit_stage_ids,
            parent_subgraph_id: None,
            collapsible,
            schema_version: 1,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn with_parent_subgraph_id(mut self, parent: impl Into<String>) -> Self {
        self.parent_subgraph_id = Some(parent.into());
        self
    }

    pub fn with_inputs(mut self, inputs: Vec<BoundarySpec>) -> Self {
        self.inputs = inputs;
        self
    }

    pub fn with_outputs(mut self, outputs: Vec<BoundarySpec>) -> Self {
        self.outputs = outputs;
        self
    }
}

/// `SubgraphInternalEdge` is one edge between two members of a subgraph. Its `role` field holds
/// the lane of the edge, such as `data`, `manifest`, `status`, `terminal` or another lane of
/// the subgraph kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubgraphInternalEdge {
    pub from_stage_id: StageId,
    pub to_stage_id: StageId,
    pub role: String,
}

impl SubgraphInternalEdge {
    pub fn new(from_stage_id: StageId, to_stage_id: StageId, lane: impl Into<String>) -> Self {
        Self {
            from_stage_id,
            to_stage_id,
            role: lane.into(),
        }
    }
}

/// `CompositeBoundaryRef` is the id of a composite and the name of one of its inputs or outputs.
///
/// The composite has each input and output once, as a [`BoundarySpec`].
/// An edge from one composite to another leaves the first through an output
/// and enters the second through an input. Such an edge has both
/// `DirectedEdge::from_output` and `DirectedEdge::to_input`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompositeBoundaryRef {
    pub subgraph_id: String,
    pub name: String,
}

impl CompositeBoundaryRef {
    pub fn new(subgraph_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            subgraph_id: subgraph_id.into(),
            name: name.into(),
        }
    }
}

/// `BoundarySpec` is one input or one output of a composite, with its name and its member stage.
/// It also has the payload event types that cross it, and a flag for the default input or output.
/// Its direction depends on the list that holds it, `inputs` or `outputs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoundarySpec {
    pub name: String,
    pub member_stage_id: StageId,
    pub payload_event_types: Vec<String>,
    pub default: bool,
}

impl BoundarySpec {
    pub fn new(
        name: impl Into<String>,
        member_stage_id: StageId,
        payload_event_types: Vec<String>,
        default: bool,
    ) -> Self {
        Self {
            name: name.into(),
            member_stage_id,
            payload_event_types,
            default,
        }
    }
}
