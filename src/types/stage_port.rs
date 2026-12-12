// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// `ExternalPortInfo` is one port of a stage and the system that the flow puts behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalPortInfo {
    pub relation: PortRelation,
    pub port: String,
    pub system: String,
    pub instance: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<SystemAddress>,
    #[serde(default, skip_serializing_if = "Acks::is_system")]
    pub acks: Acks,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requests: Vec<PortRequest>,
}

impl ExternalPortInfo {
    /// `ExternalPortInfo::system_label` gives the text after the last `::` of the system, or
    /// the system unchanged when it has no `::`.
    pub fn system_label(&self) -> &str {
        self.system.rsplit("::").next().unwrap_or(&self.system)
    }
}

/// `SystemAddress` tells where a system does its work. It is a file, a database table, a
/// method and route of the run's web host, the scheme, host and port of a server, or a model
/// at a configured endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SystemAddress {
    File(String),
    Database {
        host: String,
        database: String,
        schema: String,
        table: String,
    },
    Route(String),
    Server(String),
    Model {
        endpoint: String,
        model: String,
    },
}

/// `Acks` tells whether a system acknowledges each call that it gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acks {
    #[default]
    System,
    None,
}

impl Acks {
    /// `Acks::is_system` returns true when the system acknowledges each call.
    pub fn is_system(&self) -> bool {
        *self == Acks::System
    }
}

/// `PortRelation` tells how a stage uses its port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortRelation {
    Asks,
    Reads,
    Receives,
    Delivers,
}

/// `PortRequest` is one request that a stage sends through its port. The request of a source
/// is its query, or the event type that its decoder gives, and it has no guarantee and no
/// outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRequest {
    #[serde(rename = "type")]
    pub effect_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guarantee: Option<RequestGuarantee>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<RequestOutcome>,
}

/// `RequestGuarantee` is the execution guarantee of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestGuarantee {
    ExactlyOnce,
    AtLeastOnce,
    AtMostOnce,
}

/// `RequestOutcome` is the answer of a request. It is the facts that the stage can write, or a
/// reply that the framework records for the stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RequestOutcome {
    DomainFacts { types: Vec<String> },
    RecordedReply,
}

pub(crate) fn validate_ports(ports: &[ExternalPortInfo]) -> Result<(), &'static str> {
    let mut names = HashSet::new();
    let mut effects = HashSet::new();
    for row in ports {
        if !single_line(&row.port) || !names.insert(&row.port) {
            return Err("each port is one nonempty line, and the ports of a stage are different");
        }
        if !single_line(&row.system) {
            return Err("the system is not one nonempty line");
        }
        if row
            .address
            .as_ref()
            .is_some_and(|a| !a.parts().all(single_line))
        {
            return Err("each part of the address is one nonempty line");
        }
        let source = matches!(row.relation, PortRelation::Reads | PortRelation::Receives);
        if source && !row.acks.is_system() {
            return Err("a reads or receives row has no acknowledgement kind");
        }
        for request in &row.requests {
            if request.method.as_deref().is_some_and(|m| !single_line(m)) {
                return Err("the method of a request is not one nonempty line");
            }
            let typed = match row.relation {
                PortRelation::Receives => single_line(&request.effect_type),
                _ => valid_effect_type(&request.effect_type),
            };
            if !typed || !effects.insert(&request.effect_type) {
                return Err(
                    "each request type is an effect type or a received event type, and the request types of a stage are different",
                );
            }
            if source && (request.guarantee.is_some() || request.outcome.is_some()) {
                return Err("a reads or receives request has no guarantee and no outcome");
            }
            if !source && (request.guarantee.is_none() || request.outcome.is_none()) {
                return Err("an asks or delivers request has a guarantee and an outcome");
            }
            if let Some(RequestOutcome::DomainFacts { types }) = &request.outcome {
                if row.relation == PortRelation::Delivers {
                    return Err("a delivers row records a reply and has no domain facts");
                }
                let mut facts = HashSet::new();
                if types
                    .iter()
                    .any(|name| !single_line(name) || !facts.insert(name))
                {
                    return Err(
                        "each outcome type is one nonempty line, and the outcome types of a request are different",
                    );
                }
            }
        }
    }
    Ok(())
}

impl SystemAddress {
    /// `SystemAddress::parts` gives the parts of the address, in the order that Studio shows them.
    pub fn parts(&self) -> impl Iterator<Item = &str> {
        let parts: Vec<&str> = match self {
            SystemAddress::File(path) => vec![path],
            SystemAddress::Database {
                host,
                database,
                schema,
                table,
            } => vec![host, database, schema, table],
            SystemAddress::Route(route) => vec![route],
            SystemAddress::Server(server) => vec![server],
            SystemAddress::Model { endpoint, model } => vec![endpoint, model],
        };
        parts.into_iter()
    }
}

fn single_line(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn valid_effect_type(value: &str) -> bool {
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
