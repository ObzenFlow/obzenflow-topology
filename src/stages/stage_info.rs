// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use super::StageId;
use crate::types::{
    ExternalPortInfo, JoinMetadataInfo, MiddlewareInfo, StageRole, StageStatus,
    StageSubgraphMembership, StageType, StageTypingInfo,
};
use serde::{Deserialize, Serialize};

/// `StageInfo` holds the data of one stage in a topology. Each field other than `id`, `name`
/// and `stage_type` is an optional annotation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StageInfo {
    pub id: StageId,
    pub name: String,
    pub stage_type: StageType,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<StageStatus>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<StageRole>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_cycle_member: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub middleware: Option<MiddlewareInfo>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<ExternalPortInfo>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_metadata: Option<JoinMetadataInfo>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typing: Option<StageTypingInfo>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subgraph: Option<StageSubgraphMembership>,
}

impl StageInfo {
    /// `StageInfo::new` builds a `StageInfo` with no annotations.
    pub fn new(id: StageId, name: impl Into<String>, stage_type: StageType) -> Self {
        Self {
            id,
            name: name.into(),
            stage_type,
            status: None,
            role: None,
            is_cycle_member: None,
            middleware: None,
            ports: Vec::new(),
            join_metadata: None,
            typing: None,
            subgraph: None,
        }
    }

    /// `StageInfo::auto_named` builds a `StageInfo` with the name `stage_{id}` and no annotations.
    pub fn auto_named(id: StageId, stage_type: StageType) -> Self {
        Self::new(id, format!("stage_{id}"), stage_type)
    }

    pub fn with_status(mut self, status: StageStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn with_role(mut self, role: StageRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn with_is_cycle_member(mut self, is_cycle_member: bool) -> Self {
        self.is_cycle_member = Some(is_cycle_member);
        self
    }

    pub fn with_middleware(mut self, middleware: MiddlewareInfo) -> Self {
        self.middleware = Some(middleware);
        self
    }

    pub fn with_join_metadata(mut self, join_metadata: JoinMetadataInfo) -> Self {
        self.join_metadata = Some(join_metadata);
        self
    }

    pub fn with_typing(mut self, typing: StageTypingInfo) -> Self {
        self.typing = Some(typing);
        self
    }

    pub fn with_subgraph(mut self, subgraph: StageSubgraphMembership) -> Self {
        self.subgraph = Some(subgraph);
        self
    }
}
