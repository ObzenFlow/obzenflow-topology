// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use obzenflow_idkit::Id;
use once_cell::sync::Lazy;
use std::sync::Mutex;

pub type StageId = Id<obzenflow_topology::types::Stage>;

static COUNTER: Lazy<Mutex<u128>> = Lazy::new(|| Mutex::new(0));

pub fn next_stage_id() -> StageId {
    let mut counter = COUNTER.lock().unwrap();
    *counter += 1;

    StageId::from_bytes((*counter).to_be_bytes())
}
