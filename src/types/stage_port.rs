// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

mod values;
mod wire;

pub use values::{AddressPart, EffectType, EventType, MethodName, PortName, TypeName};

use super::stage_type::{StageRole, StageType};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

/// `ExternalPortInfo` is one port of a stage and the system that the port connects to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "wire::PortRowWire", into = "wire::PortRowWire")]
pub struct ExternalPortInfo {
    pub port: PortName,
    pub system: TypeName,
    pub instance: u32,
    pub address: Option<SystemAddress>,
    pub relation: PortRelationInfo,
}

impl ExternalPortInfo {
    /// `ExternalPortInfo::system_label` returns the text after the last `::` of the system, or
    /// the whole system when it has no `::`.
    pub fn system_label(&self) -> &str {
        let system = self.system.as_str();
        system.rsplit_once("::").map_or(system, |(_, label)| label)
    }
}

/// `PortRelationInfo` is the relation of a port to its system, with the requests of that
/// relation. Only an `asks` port and a `delivers` port have an `Acks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortRelationInfo {
    Reads {
        requests: Vec<ReadRequest>,
    },
    Receives {
        requests: Vec<ReceiveRequest>,
    },
    Asks {
        acks: Acks,
        requests: Vec<AskRequest>,
    },
    Delivers {
        acks: Acks,
        requests: Vec<DeliverRequest>,
    },
}

impl PortRelationInfo {
    /// `PortRelationInfo::kind` returns the `PortRelation` of the port.
    pub fn kind(&self) -> PortRelation {
        match self {
            Self::Reads { .. } => PortRelation::Reads,
            Self::Receives { .. } => PortRelation::Receives,
            Self::Asks { .. } => PortRelation::Asks,
            Self::Delivers { .. } => PortRelation::Delivers,
        }
    }

    fn request_types(&self) -> Vec<&str> {
        match self {
            Self::Reads { requests } => requests
                .iter()
                .map(|request| request.effect_type.as_str())
                .collect(),
            Self::Receives { requests } => requests
                .iter()
                .map(|request| request.event_type.as_str())
                .collect(),
            Self::Asks { requests, .. } => requests
                .iter()
                .map(|request| request.effect_type.as_str())
                .collect(),
            Self::Delivers { requests, .. } => requests
                .iter()
                .map(|request| request.effect_type.as_str())
                .collect(),
        }
    }
}

/// `PortRelation` is the way that a stage uses its port. The stage asks the system, reads from
/// it, receives from it or delivers to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortRelation {
    Asks,
    Reads,
    Receives,
    Delivers,
}

impl PortRelation {
    fn fits(self, role: StageRole) -> bool {
        matches!(
            (self, role),
            (Self::Reads | Self::Receives, StageRole::Producer)
                | (Self::Asks, StageRole::Processor)
                | (Self::Delivers, StageRole::Consumer)
        )
    }
}

impl fmt::Display for PortRelation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Asks => "asks",
            Self::Reads => "reads",
            Self::Receives => "receives",
            Self::Delivers => "delivers",
        })
    }
}

/// `ReadRequest` is a query that a stage sends through a `reads` port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    #[serde(rename = "type")]
    pub effect_type: EffectType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<MethodName>,
}

/// `ReceiveRequest` is the event type of the events that a system sends to a stage through a
/// `receives` port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiveRequest {
    #[serde(rename = "type")]
    pub event_type: EventType,
}

/// `AskRequest` is a request that a stage sends through an `asks` port, with its guarantee and
/// its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskRequest {
    #[serde(rename = "type")]
    pub effect_type: EffectType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<MethodName>,
    pub guarantee: RequestGuarantee,
    pub outcome: RequestOutcome,
}

impl AskRequest {
    fn repeated_fact_type(&self) -> Option<&EventType> {
        let RequestOutcome::DomainFacts { types } = &self.outcome else {
            return None;
        };
        let mut seen = HashSet::new();
        types.iter().find(|fact_type| !seen.insert(*fact_type))
    }
}

/// `DeliverRequest` is a request that a sink sends through a `delivers` port, with its
/// guarantee. The framework records the reply to each one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "wire::DeliverRequestWire", into = "wire::DeliverRequestWire")]
pub struct DeliverRequest {
    pub effect_type: EffectType,
    pub method: Option<MethodName>,
    pub guarantee: RequestGuarantee,
}

/// `RequestGuarantee` is the execution guarantee of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestGuarantee {
    ExactlyOnce,
    AtLeastOnce,
    AtMostOnce,
}

/// `RequestOutcome` is the result of an `AskRequest`. It is `DomainFacts`, with the event types
/// of the facts that the stage can write, or `RecordedReply`, a reply that the framework records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RequestOutcome {
    DomainFacts { types: Vec<EventType> },
    RecordedReply,
}

/// `Acks` is `System` when a system acknowledges each call, and `None` when it does not.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acks {
    #[default]
    System,
    None,
}

impl Acks {
    fn is_system(&self) -> bool {
        *self == Acks::System
    }
}

/// `SystemAddress` is the location of a system. It is a file, a database table, or a method and
/// route of the web host of the run. It can also be the scheme, host and port of a server, or a
/// model at a configured endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SystemAddress {
    File(AddressPart),
    Database {
        host: AddressPart,
        database: AddressPart,
        schema: AddressPart,
        table: AddressPart,
    },
    Route(AddressPart),
    Server(AddressPart),
    Model {
        endpoint: AddressPart,
        model: AddressPart,
    },
}

/// `PortRowError` is the reason that the topology crate refuses a port row, or a value of one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PortRowError {
    #[error("{value:?} is not a port name")]
    InvalidPortName { value: String },
    #[error("{value:?} is not a type name")]
    InvalidTypeName { value: String },
    #[error("{value:?} is not a method name")]
    InvalidMethodName { value: String },
    #[error("{value:?} is not an event type")]
    InvalidEventType { value: String },
    #[error("{value:?} is not an effect type")]
    InvalidEffectType { value: String },
    #[error("{value:?} is not a part of an address")]
    InvalidAddressPart { value: String },
    #[error("two ports have the name {port}")]
    DuplicatePort { port: PortName },
    #[error(
        "the stage lists the request type {request_type} two times, the second time on port {port}"
    )]
    DuplicateRequestType {
        port: PortName,
        request_type: String,
    },
    #[error("the request {request_type} of port {port} lists the fact type {fact_type} two times")]
    DuplicateFactType {
        port: PortName,
        request_type: EffectType,
        fact_type: EventType,
    },
    #[error(
        "port {port} {relation} its system, and a {stage_type} stage cannot have that relation"
    )]
    RelationNotAllowed {
        port: PortName,
        relation: PortRelation,
        stage_type: StageType,
    },
}

pub(crate) fn check_stage_ports(
    stage_type: StageType,
    ports: &[ExternalPortInfo],
) -> Result<(), PortRowError> {
    let mut names = HashSet::new();
    let mut request_types = HashSet::new();
    for row in ports {
        let relation = row.relation.kind();
        if !relation.fits(stage_type.role()) {
            return Err(PortRowError::RelationNotAllowed {
                port: row.port.clone(),
                relation,
                stage_type,
            });
        }
        if !names.insert(&row.port) {
            return Err(PortRowError::DuplicatePort {
                port: row.port.clone(),
            });
        }
        for request_type in row.relation.request_types() {
            if !request_types.insert(request_type) {
                return Err(PortRowError::DuplicateRequestType {
                    port: row.port.clone(),
                    request_type: request_type.to_owned(),
                });
            }
        }
        if let PortRelationInfo::Asks { requests, .. } = &row.relation {
            for request in requests {
                if let Some(fact_type) = request.repeated_fact_type() {
                    return Err(PortRowError::DuplicateFactType {
                        port: row.port.clone(),
                        request_type: request.effect_type.clone(),
                        fact_type: fact_type.clone(),
                    });
                }
            }
        }
    }
    Ok(())
}
