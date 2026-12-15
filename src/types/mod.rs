// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

mod backpressure;
pub mod contract;
pub mod join;
pub mod middleware;
pub mod scc_id;
mod stage_port;
pub mod stage_type;
pub mod status;
pub mod subgraphs;
pub mod typing;

use obzenflow_idkit::Id;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stage;

pub type StageId = Id<Stage>;

pub use backpressure::BackpressureInfo;
pub use contract::ContractInfo;
pub use join::JoinMetadataInfo;
pub use middleware::{
    MiddlewareAttachmentInfo, MiddlewareAttachmentKey, MiddlewareAuthoredSite,
    MiddlewareDetailsInfo, MiddlewareFamily, MiddlewareInfo, MiddlewareInfoError,
    MiddlewareOperation, MiddlewareSettingInfo, MiddlewareSettingsInfo, ResolvedSettingInfo,
    SettingProvenanceInfo, SettingSubject, SettingValueInfo,
};
pub use scc_id::SccId;
pub(crate) use stage_port::check_stage_ports;
pub use stage_port::{
    Acks, AddressPart, AskRequest, DeliverRequest, EffectType, EventType, ExternalPortInfo,
    MethodName, PortName, PortRelation, PortRelationInfo, PortRowError, ReadRequest,
    ReceiveRequest, RequestGuarantee, RequestOutcome, SystemAddress, TypeName,
};
pub use stage_type::{StageRole, StageType};
pub use status::StageStatus;
pub use subgraphs::{
    BoundarySpec, CompositeBoundaryRef, StageSubgraphMembership, SubgraphInternalEdge,
    TopologySubgraphInfo,
};
pub use typing::{
    EdgeTypingInfo, EdgeTypingLabelSource, EdgeTypingRole, StageTypingInfo, TypeHintInfo,
};
