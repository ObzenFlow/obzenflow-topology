// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use crate::stages::StageId;
use crate::types::{CompositeBoundaryRef, ContractInfo, EdgeTypingInfo};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

/// Edge direction kind - preserves operator semantics (`|>` vs `<|`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// Forward data flow (a |> b)
    Forward,
    /// Backward data flow / backpressure (a <| b)
    Backward,
}

impl std::fmt::Display for EdgeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EdgeKind::Forward => write!(f, "|>"),
            EdgeKind::Backward => write!(f, "<|"),
        }
    }
}

/// Directed edge - explicit flow direction between stages.
///
/// Structural fields (`from`, `to`, `kind`) drive validation and traversal.
/// `backpressure`, `contracts`, and `typing` are optional product annotations
/// populated during flow build. `from_output` and `to_input` are the
/// structural exception. `from_output` names the output of a composite that
/// the edge leaves, and `to_input` names the input of a composite that the
/// edge enters. Validation checks them against the graph cut, and runtime
/// boundary classification reads them. Edge identity and traversal use only
/// the physical triple.
///
/// Equality and hashing intentionally consider only the structural triple
/// `(from, to, kind)`. Two edges with the same endpoints but different
/// annotations are treated as the same edge for deduplication purposes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DirectedEdge {
    pub from: StageId,
    pub to: StageId,
    pub kind: EdgeKind,

    /// Resolved transport policy, present before the first event or metric.
    /// Omitted when this edge has no backpressure plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backpressure: Option<crate::BackpressureInfo>,

    /// Structural contracts attached to this edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contracts: Option<Vec<ContractInfo>>,

    /// Derived per-edge payload typing projection (FLOWIP-114b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typing: Option<EdgeTypingInfo>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_output: Option<CompositeBoundaryRef>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_input: Option<CompositeBoundaryRef>,
}

impl DirectedEdge {
    pub fn new(from: StageId, to: StageId, kind: EdgeKind) -> Self {
        Self {
            from,
            to,
            kind,
            backpressure: None,
            contracts: None,
            typing: None,
            from_output: None,
            to_input: None,
        }
    }

    pub fn with_contracts(mut self, contracts: Vec<ContractInfo>) -> Self {
        self.contracts = Some(contracts);
        self
    }

    pub fn with_typing(mut self, typing: EdgeTypingInfo) -> Self {
        self.typing = Some(typing);
        self
    }

    pub fn with_from_output(mut self, output: CompositeBoundaryRef) -> Self {
        self.from_output = Some(output);
        self
    }

    pub fn with_to_input(mut self, input: CompositeBoundaryRef) -> Self {
        self.to_input = Some(input);
        self
    }
}

impl PartialEq for DirectedEdge {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to && self.kind == other.kind
    }
}

impl Eq for DirectedEdge {}

impl Hash for DirectedEdge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.from.hash(state);
        self.to.hash(state);
        self.kind.hash(state);
    }
}

impl std::fmt::Display for DirectedEdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} {}", self.from, self.kind, self.to)
    }
}
