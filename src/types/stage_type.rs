// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! The `stage_type` module holds the kind and the connection role of a stage.

use serde::{Deserialize, Serialize};

/// `StageType` is the kind of a stage in a flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageType {
    /// `FiniteSource` is a source that ends, such as a file reader.
    FiniteSource,

    /// `InfiniteSource` is a source that does not end by itself, such as a network listener.
    InfiniteSource,

    /// `Transform` is a stage that transforms input events into output events.
    Transform,

    /// `Sink` is a terminal stage that consumes events, such as a database writer.
    Sink,

    /// `Stateful` is a stage that keeps internal state across events.
    Stateful,

    /// `Join` is a stage that joins events from more than one upstream stage.
    Join,

    /// `Merge` is a stage that combines upstream events of one type with a framework strategy.
    Merge,
}

impl StageType {
    /// `StageType::is_source` tells whether the stage type is a finite or an infinite source.
    pub fn is_source(&self) -> bool {
        matches!(self, StageType::FiniteSource | StageType::InfiniteSource)
    }

    /// `StageType::is_finite_source` tells whether the stage type is `FiniteSource`.
    pub fn is_finite_source(&self) -> bool {
        matches!(self, StageType::FiniteSource)
    }

    /// `StageType::is_infinite_source` tells whether the stage type is `InfiniteSource`.
    pub fn is_infinite_source(&self) -> bool {
        matches!(self, StageType::InfiniteSource)
    }

    /// `StageType::generates_events` tells whether the stage type generates events. It returns
    /// `true` only for a source.
    pub fn generates_events(&self) -> bool {
        self.is_source()
    }

    /// `StageType::consumes_events` tells whether the stage type consumes events. It returns
    /// `true` for each stage type that is not a source.
    pub fn consumes_events(&self) -> bool {
        !self.is_source()
    }

    /// `StageType::is_terminal` tells whether the stage type is terminal. It returns `true` only
    /// for `Sink`.
    pub fn is_terminal(&self) -> bool {
        matches!(self, StageType::Sink)
    }

    /// `StageType::as_str` gives the snake case name of the stage type, as serde writes it.
    pub fn as_str(&self) -> &'static str {
        match self {
            StageType::FiniteSource => "finite_source",
            StageType::InfiniteSource => "infinite_source",
            StageType::Transform => "transform",
            StageType::Sink => "sink",
            StageType::Stateful => "stateful",
            StageType::Join => "join",
            StageType::Merge => "merge",
        }
    }
}

impl std::fmt::Display for StageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// `StageRole` is the connection role of a stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageRole {
    /// `Producer` is the role of a source, with no incoming edges.
    Producer,
    /// `Processor` is the role of a stage that consumes and produces events, with incoming and
    /// outgoing edges.
    Processor,
    /// `Consumer` is the role of a sink, with no outgoing forward edges.
    Consumer,
}

impl std::fmt::Display for StageRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            StageRole::Producer => "producer",
            StageRole::Processor => "processor",
            StageRole::Consumer => "consumer",
        };
        write!(f, "{s}")
    }
}

impl StageType {
    /// `StageType::role` gives the connection role of the stage type. The topology validation
    /// uses the role to check each edge.
    pub fn role(&self) -> StageRole {
        match self {
            StageType::FiniteSource | StageType::InfiniteSource => StageRole::Producer,
            StageType::Transform | StageType::Stateful | StageType::Join | StageType::Merge => {
                StageRole::Processor
            }
            StageType::Sink => StageRole::Consumer,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_is_a_processor_spelled_merge() {
        assert_eq!(StageType::Merge.role(), StageRole::Processor);
        assert_eq!(StageType::Merge.as_str(), "merge");
        assert_eq!(
            serde_json::to_string(&StageType::Merge).unwrap(),
            "\"merge\""
        );
        assert!(StageType::Merge.consumes_events());
        assert!(!StageType::Merge.is_source());
    }
}
