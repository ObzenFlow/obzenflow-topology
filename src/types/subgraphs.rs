// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! Logical subgraph annotations (FLOWIP-086z-part-2, extended by FLOWIP-128a).
//!
//! Subgraph membership identifies stages that participate in higher-level
//! composite shapes (e.g. `ai_map_reduce:digest`). Each stage carries an
//! optional `StageSubgraphMembership`; the topology carries an overall
//! registry of `TopologySubgraphInfo` entries describing the shape.
//!
//! These types are `#[non_exhaustive]` and have structural constructors, as
//! `StageInfo` has. So a new optional field does not break the serde form or
//! the Rust API. Identity strings (`role`, the names of inputs and outputs,
//! edge lane strings, `kind`) are durable identifiers. A new name for one
//! breaks compatibility.

use crate::stages::StageId;
use serde::{Deserialize, Serialize};

fn schema_version_one() -> u32 {
    1
}

// serde's skip_serializing_if predicate takes the field by reference
fn is_schema_version_one(version: &u32) -> bool {
    *version == 1
}

/// Per-stage logical subgraph membership.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StageSubgraphMembership {
    pub subgraph_id: String,
    pub kind: String,
    pub binding: String,
    /// Stable member role id (`[a-z][a-z0-9_]*`, unique per composite).
    pub role: String,
    pub order: u16,
    pub is_entry: bool,
    pub is_exit: bool,
    /// Kind-scoped member classification (FLOWIP-128a D2), e.g. saga's
    /// `compensatable` / `retriable` / `pivot` / `compensation` / `driver`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
}

impl StageSubgraphMembership {
    /// Construct with annotations unset.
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

/// Registry entry describing one logical subgraph.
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
    /// Manifest schema version. Absent means 1; serialized only when > 1.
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

/// One internal edge within a subgraph; carries the structural endpoints
/// plus a lane label (`data`, `manifest`, `status`, `terminal`, or a
/// kind-declared extra; FLOWIP-128a D3). The field keeps its historical
/// `role` name for serialization compatibility; it is a lane, not a D2
/// member role.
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

/// `CompositeBoundaryRef` names one input or one output of a composite.
///
/// The composite declares each input and output once, as a [`BoundarySpec`].
/// An edge from one composite to another leaves the first through an output
/// and enters the second through an input. That edge sets both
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

/// `BoundarySpec` declares one input or one output of a composite, with its
/// name, the member stage that holds it, the payload event types that cross it
/// and whether it is the default. The list that holds it, `inputs` or
/// `outputs`, gives its direction.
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
