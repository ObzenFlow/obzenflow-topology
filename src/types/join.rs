// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! The `join` module holds the metadata of join stages.

use crate::stages::StageId;
use serde::{Deserialize, Serialize};

/// `JoinMetadataInfo` is the catalog sources and the stream sources of a `Join` stage. A catalog
/// source sends events to the reference input of the join.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinMetadataInfo {
    pub catalog_source_ids: Vec<StageId>,
    pub stream_source_ids: Vec<StageId>,
}

impl JoinMetadataInfo {
    pub fn new(catalog_source_ids: Vec<StageId>, stream_source_ids: Vec<StageId>) -> Self {
        Self {
            catalog_source_ids,
            stream_source_ids,
        }
    }
}
