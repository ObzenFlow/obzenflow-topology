// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use crate::stages::StageId;
use core::fmt;

/// `PortId` is the id of one inlet or outlet of a stage.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct PortId {
    pub stage: StageId,
    pub port: usize,
}

impl PortId {
    pub fn new(stage: StageId, port: usize) -> Self {
        Self { stage, port }
    }
}

impl fmt::Display for PortId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:port{}", self.stage, self.port)
    }
}

/// `Shape` is the set of inlets and outlets of a stage.
#[derive(Debug, Clone)]
pub enum Shape {
    /// `Source` is the shape of a stage with no inlet and one outlet.
    Source { out: PortId },

    /// `Flow` is the shape of a stage with one inlet and one outlet.
    Flow { in_port: PortId, out: PortId },

    /// `Sink` is the shape of a stage with one inlet and no outlet.
    Sink { in_port: PortId },

    /// `Broadcast` is the shape of a stage with one inlet and a list of outlets.
    Broadcast { in_port: PortId, outs: Vec<PortId> },

    /// `Merge` is the shape of a stage with a list of inlets and one outlet.
    Merge { ins: Vec<PortId>, out: PortId },
}

impl Shape {
    /// `Shape::inlets` returns the inlets of the shape.
    pub fn inlets(&self) -> Vec<&PortId> {
        match self {
            Shape::Source { .. } => vec![],
            Shape::Flow { in_port, .. } => vec![in_port],
            Shape::Sink { in_port } => vec![in_port],
            Shape::Broadcast { in_port, .. } => vec![in_port],
            Shape::Merge { ins, .. } => ins.iter().collect(),
        }
    }

    /// `Shape::outlets` returns the outlets of the shape.
    pub fn outlets(&self) -> Vec<&PortId> {
        match self {
            Shape::Source { out } => vec![out],
            Shape::Flow { out, .. } => vec![out],
            Shape::Sink { .. } => vec![],
            Shape::Broadcast { outs, .. } => outs.iter().collect(),
            Shape::Merge { out, .. } => vec![out],
        }
    }

    /// `Shape::new_source` builds a `Source` shape for `stage`, with its outlet at port 0.
    pub fn new_source(stage: StageId) -> Self {
        Shape::Source {
            out: PortId::new(stage, 0),
        }
    }

    /// `Shape::new_flow` builds a `Flow` shape for `stage`, with its inlet at port 0 and its
    /// outlet at port 1.
    pub fn new_flow(stage: StageId) -> Self {
        Shape::Flow {
            in_port: PortId::new(stage, 0),
            out: PortId::new(stage, 1),
        }
    }

    /// `Shape::new_sink` builds a `Sink` shape for `stage`, with its inlet at port 0.
    pub fn new_sink(stage: StageId) -> Self {
        Shape::Sink {
            in_port: PortId::new(stage, 0),
        }
    }
}
