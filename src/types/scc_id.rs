// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use obzenflow_idkit::Id;

/// `Scc` is the marker type of `SccId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scc;

/// `SccId` is the identifier of one strongly connected component (SCC) of a topology. It has
/// the bytes of the lowest `StageId` in the SCC, and it can change when the topology changes.
pub type SccId = Id<Scc>;
