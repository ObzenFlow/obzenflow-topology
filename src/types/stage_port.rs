// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use super::stage_type::{StageRole, StageType};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

/// `ExternalPortInfo` is one port of a stage and the system that the port connects to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "PortRowWire", into = "PortRowWire")]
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
        system.rsplit("::").next().unwrap_or(system)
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
#[serde(from = "DeliverRequestWire", into = "DeliverRequestWire")]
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

macro_rules! one_line_type {
    ($(#[$doc:meta])* $name:ident { $field:ident }, $invalid:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name {
            $field: String,
        }

        impl $name {
            #[doc = concat!("`", stringify!($name), "::as_str` returns the value as text.")]
            pub fn as_str(&self) -> &str {
                &self.$field
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.$field
            }
        }

        impl TryFrom<String> for $name {
            type Error = PortRowError;

            fn try_from($field: String) -> Result<Self, PortRowError> {
                if is_one_line(&$field) {
                    Ok(Self { $field })
                } else {
                    Err(PortRowError::$invalid { value: $field })
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = PortRowError;

            fn try_from(value: &str) -> Result<Self, PortRowError> {
                Self::try_from(value.to_owned())
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.$field
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.$field)
            }
        }
    };
}

one_line_type!(
    /// `PortName` is the name of a port, such as `PaymentGatewayPort`. It is not empty, has no
    /// control character and has no space at its start or end.
    PortName { name },
    InvalidPortName
);

one_line_type!(
    /// `TypeName` is the name of the type of a system, as `std::any::type_name` writes it. It is
    /// not empty, has no control character and has no space at its start or end.
    TypeName { name },
    InvalidTypeName
);

one_line_type!(
    /// `MethodName` is the name of a method of a port, such as `authorize`. It is not empty, has
    /// no control character and has no space at its start or end.
    MethodName { name },
    InvalidMethodName
);

one_line_type!(
    /// `EventType` is the event type of a fact or of a received event, such as
    /// `payment.authorized`. It is not empty, has no control character and has no space at its
    /// start or end.
    EventType { name },
    InvalidEventType
);

one_line_type!(
    /// `AddressPart` is one part of a `SystemAddress`, such as a host, a table or a model. It is
    /// not empty, has no control character and has no space at its start or end.
    AddressPart { part },
    InvalidAddressPart
);

/// `EffectType` is the type of a request, such as `payment.authorize`. It has one or more parts
/// with a dot between them, and it is at most 255 bytes. Each part starts with an ASCII letter or
/// `_`, has only ASCII letters, digits and `_`, and is at most 64 bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EffectType {
    name: String,
}

impl EffectType {
    /// `EffectType::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl AsRef<str> for EffectType {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for EffectType {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_effect_type(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidEffectType { value: name })
        }
    }
}

impl TryFrom<&str> for EffectType {
    type Error = PortRowError;

    fn try_from(value: &str) -> Result<Self, PortRowError> {
        Self::try_from(value.to_owned())
    }
}

impl From<EffectType> for String {
    fn from(value: EffectType) -> Self {
        value.name
    }
}

impl fmt::Display for EffectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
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

fn is_one_line(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn is_effect_type(value: &str) -> bool {
    value.len() <= 255
        && value.split('.').all(|part| {
            let bytes = part.as_bytes();
            bytes.len() <= 64
                && bytes
                    .first()
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                && bytes
                    .iter()
                    .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        })
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "relation", rename_all = "snake_case", deny_unknown_fields)]
enum PortRowWire {
    Asks {
        port: PortName,
        system: TypeName,
        instance: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        address: Option<SystemAddress>,
        #[serde(default, skip_serializing_if = "Acks::is_system")]
        acks: Acks,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        requests: Vec<AskRequest>,
    },
    Reads {
        port: PortName,
        system: TypeName,
        instance: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        address: Option<SystemAddress>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        requests: Vec<ReadRequest>,
    },
    Receives {
        port: PortName,
        system: TypeName,
        instance: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        address: Option<SystemAddress>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        requests: Vec<ReceiveRequest>,
    },
    Delivers {
        port: PortName,
        system: TypeName,
        instance: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        address: Option<SystemAddress>,
        #[serde(default, skip_serializing_if = "Acks::is_system")]
        acks: Acks,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        requests: Vec<DeliverRequest>,
    },
}

impl From<PortRowWire> for ExternalPortInfo {
    fn from(wire: PortRowWire) -> Self {
        let (port, system, instance, address, relation) = match wire {
            PortRowWire::Asks {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            } => (
                port,
                system,
                instance,
                address,
                PortRelationInfo::Asks { acks, requests },
            ),
            PortRowWire::Reads {
                port,
                system,
                instance,
                address,
                requests,
            } => (
                port,
                system,
                instance,
                address,
                PortRelationInfo::Reads { requests },
            ),
            PortRowWire::Receives {
                port,
                system,
                instance,
                address,
                requests,
            } => (
                port,
                system,
                instance,
                address,
                PortRelationInfo::Receives { requests },
            ),
            PortRowWire::Delivers {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            } => (
                port,
                system,
                instance,
                address,
                PortRelationInfo::Delivers { acks, requests },
            ),
        };
        Self {
            port,
            system,
            instance,
            address,
            relation,
        }
    }
}

impl From<ExternalPortInfo> for PortRowWire {
    fn from(row: ExternalPortInfo) -> Self {
        let ExternalPortInfo {
            port,
            system,
            instance,
            address,
            relation,
        } = row;
        match relation {
            PortRelationInfo::Asks { acks, requests } => Self::Asks {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            },
            PortRelationInfo::Reads { requests } => Self::Reads {
                port,
                system,
                instance,
                address,
                requests,
            },
            PortRelationInfo::Receives { requests } => Self::Receives {
                port,
                system,
                instance,
                address,
                requests,
            },
            PortRelationInfo::Delivers { acks, requests } => Self::Delivers {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeliverRequestWire {
    #[serde(rename = "type")]
    effect_type: EffectType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    method: Option<MethodName>,
    guarantee: RequestGuarantee,
    outcome: RecordedReplyOutcome,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum RecordedReplyOutcome {
    RecordedReply,
}

impl From<DeliverRequestWire> for DeliverRequest {
    fn from(wire: DeliverRequestWire) -> Self {
        Self {
            effect_type: wire.effect_type,
            method: wire.method,
            guarantee: wire.guarantee,
        }
    }
}

impl From<DeliverRequest> for DeliverRequestWire {
    fn from(request: DeliverRequest) -> Self {
        Self {
            effect_type: request.effect_type,
            method: request.method,
            guarantee: request.guarantee,
            outcome: RecordedReplyOutcome::RecordedReply,
        }
    }
}
