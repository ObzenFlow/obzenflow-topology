// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! `obzenflow_topology` contains the types for the topology of a flow, which is the
//! graph of its stages and edges. ObzenFlow and Studio both use this graph. The crate
//! compiles for the `wasm32-unknown-unknown` WebAssembly target.

#![allow(clippy::module_inception)]
#![allow(clippy::result_large_err)]

pub mod builder;
pub mod stages;
pub mod topology;
pub mod types;
pub mod validation;

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) mod test_ids;

#[cfg(test)]
pub use test_ids::next_stage_id;

pub use builder::TopologyBuilder;
pub use stages::StageInfo;
pub use topology::{DirectedEdge, EdgeKind, Topology, TopologyMetrics, ValidationLevel};
pub use types::{
    Acks, AddressPart, AskRequest, DeliverRequest, EffectType, EventType, ExternalPortInfo,
    MethodName, PortName, PortRelation, PortRelationInfo, PortRowError, ReadRequest,
    ReceiveRequest, RequestGuarantee, RequestOutcome, SystemAddress, TypeName,
};
pub use types::{
    BackpressureInfo, BoundarySpec, CompositeBoundaryRef, ContractInfo, EdgeTypingInfo,
    EdgeTypingLabelSource, EdgeTypingRole, JoinMetadataInfo, MiddlewareAttachmentInfo,
    MiddlewareAuthoredSite, MiddlewareFamily, MiddlewareInfo, MiddlewareOperation, SccId, StageId,
    StageRole, StageStatus, StageSubgraphMembership, StageType, StageTypingInfo,
    SubgraphInternalEdge, TopologySubgraphInfo, TypeHintInfo,
};
pub use types::{
    MiddlewareAttachmentKey, MiddlewareDetailsInfo, MiddlewareInfoError, MiddlewareSettingInfo,
    MiddlewareSettingsInfo, ResolvedSettingInfo, SettingProvenanceInfo, SettingSubject,
    SettingValueInfo,
};
pub use validation::{TopologyError, ValidationResult};
