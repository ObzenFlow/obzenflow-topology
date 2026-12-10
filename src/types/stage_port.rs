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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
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

/// `PortRelation` tells how a stage uses its port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortRelation {
    Asks,
    Reads,
    Receives,
    Delivers,
}

/// `PortRequest` is one request that a stage can send through its port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRequest {
    #[serde(rename = "type")]
    pub effect_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub guarantee: RequestGuarantee,
    pub outcome: RequestOutcome,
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
        if row.resource.as_deref().is_some_and(|r| !single_line(r)) {
            return Err("the resource is not one nonempty line");
        }
        if matches!(row.relation, PortRelation::Reads | PortRelation::Receives)
            && !row.requests.is_empty()
        {
            return Err("a reads or receives row has no requests");
        }
        for request in &row.requests {
            if request.method.as_deref().is_some_and(|m| !single_line(m)) {
                return Err("the method of a request is not one nonempty line");
            }
            if !valid_effect_type(&request.effect_type) || !effects.insert(&request.effect_type) {
                return Err(
                    "each request type is an effect type, and the request types of a stage are different",
                );
            }
            if let RequestOutcome::DomainFacts { types } = &request.outcome {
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
