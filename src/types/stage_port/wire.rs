// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use super::{
    Acks, AskRequest, DeliverRequest, EffectType, ExternalPortInfo, MethodName, PortName,
    PortRelationInfo, ReadRequest, ReceiveRequest, RequestGuarantee, SystemAddress, TypeName,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "relation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum PortRowWire {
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
        match wire {
            PortRowWire::Asks {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            } => Self {
                port,
                system,
                instance,
                address,
                relation: PortRelationInfo::Asks { acks, requests },
            },
            PortRowWire::Reads {
                port,
                system,
                instance,
                address,
                requests,
            } => Self {
                port,
                system,
                instance,
                address,
                relation: PortRelationInfo::Reads { requests },
            },
            PortRowWire::Receives {
                port,
                system,
                instance,
                address,
                requests,
            } => Self {
                port,
                system,
                instance,
                address,
                relation: PortRelationInfo::Receives { requests },
            },
            PortRowWire::Delivers {
                port,
                system,
                instance,
                address,
                acks,
                requests,
            } => Self {
                port,
                system,
                instance,
                address,
                relation: PortRelationInfo::Delivers { acks, requests },
            },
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
pub(super) struct DeliverRequestWire {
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
