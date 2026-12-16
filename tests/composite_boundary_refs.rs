// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use obzenflow_topology::{
    BoundarySpec, CompositeBoundaryRef, DirectedEdge, EdgeKind, StageId, StageInfo, StageType,
    Topology, TopologySubgraphInfo, ValidationLevel,
};

fn stage_id(n: u128) -> StageId {
    StageId::from_bytes(n.to_be_bytes())
}

fn fixture(
    annotate_input: bool,
    annotate_output: bool,
) -> (Topology, StageId, StageId, StageId, StageId) {
    let source = stage_id(1);
    let entry = stage_id(2);
    let exit = stage_id(3);
    let sink = stage_id(4);
    let composite = "test:branch";

    let mut into_branch = DirectedEdge::new(source, entry, EdgeKind::Forward);
    if annotate_input {
        into_branch = into_branch.with_to_input(CompositeBoundaryRef::new(composite, "in"));
    }
    let mut out_of_branch = DirectedEdge::new(exit, sink, EdgeKind::Forward);
    if annotate_output {
        out_of_branch = out_of_branch.with_from_output(CompositeBoundaryRef::new(composite, "out"));
    }

    let topology = Topology::new_unvalidated(
        vec![
            StageInfo::new(source, "source", StageType::FiniteSource),
            StageInfo::new(entry, "entry", StageType::Transform),
            StageInfo::new(exit, "exit", StageType::Transform),
            StageInfo::new(sink, "sink", StageType::Sink),
        ],
        vec![
            into_branch,
            DirectedEdge::new(entry, exit, EdgeKind::Forward),
            out_of_branch,
        ],
    )
    .expect("structural topology")
    .with_subgraphs(vec![TopologySubgraphInfo::new(
        composite,
        "test",
        "branch",
        "branch",
        vec![entry, exit],
        vec![],
        vec![entry],
        vec![exit],
        true,
    )
    .with_inputs(vec![BoundarySpec::new(
        "in",
        entry,
        vec!["test.input.v1".into()],
        true,
    )])
    .with_outputs(vec![BoundarySpec::new(
        "out",
        exit,
        vec!["test.output.v1".into()],
        true,
    )])]);

    (topology, source, entry, exit, sink)
}

#[test]
fn named_cut_bindings_validate() {
    let (topology, ..) = fixture(true, true);
    topology
        .validate_with_level(ValidationLevel::Structural)
        .expect("every crossing edge names its input or output");
}

#[test]
fn crossing_edge_without_binding_fails_loud() {
    let (topology, ..) = fixture(true, false);
    let error = topology
        .validate_with_level(ValidationLevel::Structural)
        .expect_err("an output cut that names nothing must fail");
    assert!(error.to_string().contains("names no input or output"));

    let wire = serde_json::to_value(&topology).unwrap();
    let error = serde_json::from_value::<Topology>(wire)
        .expect_err("a graph cut that names nothing must fail during deserialization");
    assert!(error.to_string().contains("names no input or output"));
}

#[test]
fn internal_edge_boundary_ref_refused() {
    let (topology, source, entry, exit, sink) = fixture(true, true);
    let subgraphs = topology.subgraphs().to_vec();
    let malformed = Topology::new_unvalidated(
        vec![
            StageInfo::new(source, "source", StageType::FiniteSource),
            StageInfo::new(entry, "entry", StageType::Transform),
            StageInfo::new(exit, "exit", StageType::Transform),
            StageInfo::new(sink, "sink", StageType::Sink),
        ],
        vec![
            DirectedEdge::new(source, entry, EdgeKind::Forward)
                .with_to_input(CompositeBoundaryRef::new("test:branch", "in")),
            DirectedEdge::new(entry, exit, EdgeKind::Forward)
                .with_from_output(CompositeBoundaryRef::new("test:branch", "out")),
            DirectedEdge::new(exit, sink, EdgeKind::Forward)
                .with_from_output(CompositeBoundaryRef::new("test:branch", "out")),
        ],
    )
    .expect("structural topology")
    .with_subgraphs(subgraphs);

    let error = malformed
        .validate_composite_boundaries()
        .expect_err("internal annotation must fail");
    assert!(error.to_string().contains("does not cross output 'out'"));
}

#[test]
fn overlapping_payload_ownership_fails_loud() {
    let (topology, source, entry, exit, sink) = fixture(true, true);
    let mut subgraph = topology.subgraphs()[0].clone();
    subgraph.outputs.push(BoundarySpec::new(
        "also_out",
        exit,
        vec!["test.output.v1".into()],
        false,
    ));
    let malformed = Topology::new_unvalidated(
        vec![
            StageInfo::new(source, "source", StageType::FiniteSource),
            StageInfo::new(entry, "entry", StageType::Transform),
            StageInfo::new(exit, "exit", StageType::Transform),
            StageInfo::new(sink, "sink", StageType::Sink),
        ],
        topology.edges().to_vec(),
    )
    .expect("structural topology")
    .with_subgraphs(vec![subgraph]);

    let error = malformed
        .validate_composite_boundaries()
        .expect_err("one payload cannot have two owners on one side");
    assert!(error.to_string().contains("owned by both outputs"));
}

#[test]
fn an_edge_without_a_composite_cut_omits_the_binding_field() {
    let edge = DirectedEdge::new(stage_id(10), stage_id(11), EdgeKind::Forward);
    assert_eq!(
        serde_json::to_value(edge).expect("edge serializes"),
        serde_json::json!({
            "from": stage_id(10),
            "to": stage_id(11),
            "kind": "forward"
        })
    );
}

#[test]
fn canonical_json_pins_multi_output_and_composite_to_composite_cut_refs() {
    let source = stage_id(20);
    let branch_entry = stage_id(21);
    let completed = stage_id(22);
    let failed = stage_id(23);
    let audit_entry = stage_id(24);
    let audit_exit = stage_id(25);
    let sink = stage_id(26);

    let branch = TopologySubgraphInfo::new(
        "saga:checkout",
        "saga",
        "checkout",
        "checkout",
        vec![branch_entry, completed, failed],
        vec![],
        vec![branch_entry],
        vec![completed, failed],
        true,
    )
    .with_inputs(vec![BoundarySpec::new(
        "commands",
        branch_entry,
        vec!["checkout.command.v1".into()],
        true,
    )])
    .with_outputs(vec![
        BoundarySpec::new(
            "completed",
            completed,
            vec!["checkout.completed.v1".into()],
            true,
        ),
        BoundarySpec::new("failed", failed, vec!["checkout.failed.v1".into()], false),
    ]);
    let audit = TopologySubgraphInfo::new(
        "audit:orders",
        "audit",
        "orders",
        "orders",
        vec![audit_entry, audit_exit],
        vec![],
        vec![audit_entry],
        vec![audit_exit],
        true,
    )
    .with_inputs(vec![BoundarySpec::new(
        "in",
        audit_entry,
        vec!["checkout.completed.v1".into()],
        true,
    )])
    .with_outputs(vec![BoundarySpec::new(
        "out",
        audit_exit,
        vec!["audit.recorded.v1".into()],
        true,
    )]);

    let bridge = DirectedEdge::new(completed, audit_entry, EdgeKind::Forward)
        .with_from_output(CompositeBoundaryRef::new("saga:checkout", "completed"))
        .with_to_input(CompositeBoundaryRef::new("audit:orders", "in"));
    let topology = Topology::new_unvalidated(
        vec![
            StageInfo::new(source, "source", StageType::FiniteSource),
            StageInfo::new(branch_entry, "branch_entry", StageType::Transform),
            StageInfo::new(completed, "completed", StageType::Transform),
            StageInfo::new(failed, "failed", StageType::Transform),
            StageInfo::new(audit_entry, "audit_entry", StageType::Transform),
            StageInfo::new(audit_exit, "audit_exit", StageType::Transform),
            StageInfo::new(sink, "sink", StageType::Sink),
        ],
        vec![
            DirectedEdge::new(source, branch_entry, EdgeKind::Forward)
                .with_to_input(CompositeBoundaryRef::new("saga:checkout", "commands")),
            DirectedEdge::new(branch_entry, completed, EdgeKind::Forward),
            DirectedEdge::new(branch_entry, failed, EdgeKind::Forward),
            bridge,
            DirectedEdge::new(failed, sink, EdgeKind::Forward)
                .with_from_output(CompositeBoundaryRef::new("saga:checkout", "failed")),
            DirectedEdge::new(audit_entry, audit_exit, EdgeKind::Forward),
            DirectedEdge::new(audit_exit, sink, EdgeKind::Forward)
                .with_from_output(CompositeBoundaryRef::new("audit:orders", "out")),
        ],
    )
    .unwrap()
    .with_subgraphs(vec![branch, audit]);
    topology
        .validate_composite_boundaries()
        .expect("named multi-output and composite-to-composite cuts validate");

    let mut wire = serde_json::to_value(&topology).unwrap();
    let bridge = wire["edges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|edge| {
            edge["from"] == serde_json::to_value(completed).unwrap()
                && edge["to"] == serde_json::to_value(audit_entry).unwrap()
        })
        .unwrap();
    assert_eq!(
        bridge["from_output"],
        serde_json::json!({"subgraph_id": "saga:checkout", "name": "completed"})
    );
    assert_eq!(
        bridge["to_input"],
        serde_json::json!({"subgraph_id": "audit:orders", "name": "in"})
    );
    let payloads: Vec<_> = wire["subgraphs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|subgraph| {
            let inputs = subgraph["inputs"].as_array().unwrap();
            let outputs = subgraph["outputs"].as_array().unwrap();
            inputs.iter().chain(outputs)
        })
        .flat_map(|spec| spec["payload_event_types"].as_array().unwrap())
        .filter_map(serde_json::Value::as_str)
        .collect();
    assert!(payloads.contains(&"checkout.completed.v1"));
    assert!(!payloads.iter().any(|payload| payload.contains(".v1.v1")));

    serde_json::from_value::<Topology>(wire.clone()).expect("a complete graph cut round-trips");

    for edge in wire["edges"].as_array_mut().unwrap() {
        let edge = edge.as_object_mut().unwrap();
        edge.remove("from_output");
        edge.remove("to_input");
    }
    let error = serde_json::from_value::<Topology>(wire)
        .expect_err("a graph whose cuts name nothing must be regenerated");
    assert!(error.to_string().contains("names no input or output"));
}
