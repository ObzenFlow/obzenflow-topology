// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use obzenflow_topology::{
    AddressPart, PortRowError, StageId, SystemAddress, Topology, TopologyError,
};
use serde_json::{json, Value};

const PROCESSOR: &str = "payment_gateway_resilience::gateway::SimulatedProcessor";

fn document() -> Value {
    json!({
        "stages": [{
            "id": "00000000000000000000000001", "name": "authorize_payment", "stage_type": "transform",
            "ports": [{ "relation":"asks", "port":"PaymentGatewayPort", "system":PROCESSOR, "instance":1,
                "requests":[{"type":"payment.authorize","method":"authorize","guarantee":"exactly_once",
                    "outcome":{"kind":"domain_facts","types":["payment.authorized","payment.declined"]}}] }]
        }, { "id": "00000000000000000000000002", "name": "paid", "stage_type": "sink" }],
        "edges": [{ "from":"00000000000000000000000001", "to":"00000000000000000000000002", "kind":"forward" }],
        "subgraphs": []
    })
}

fn source_document(row: Value) -> Value {
    let mut doc = document();
    doc["stages"][0]["stage_type"] = json!("finite_source");
    doc["stages"][0]["ports"] = json!([row]);
    doc
}

fn authorize_payment() -> StageId {
    StageId::from_bytes(1_u128.to_be_bytes())
}

fn part(text: &str) -> AddressPart {
    AddressPart::try_from(text).unwrap()
}

fn refusal(doc: Value) -> String {
    serde_json::from_value::<Topology>(doc)
        .unwrap_err()
        .to_string()
}

#[test]
fn ports_payment_roundtrips() {
    let doc = document();
    let topology: Topology = serde_json::from_value(doc.clone()).unwrap();
    let port = &topology.stage_info(authorize_payment()).unwrap().ports[0];
    assert_eq!(port.system.as_str(), PROCESSOR);
    assert_eq!(serde_json::to_value(topology).unwrap(), doc);
}

#[test]
fn system_label_returns_last_segment() {
    let topology: Topology = serde_json::from_value(document()).unwrap();
    let port = &topology.stage_info(authorize_payment()).unwrap().ports[0];
    assert_eq!(port.system_label(), "SimulatedProcessor");

    let mut doc = document();
    doc["stages"][0]["ports"][0]["system"] = json!("ollama");
    let topology: Topology = serde_json::from_value(doc).unwrap();
    let port = &topology.stage_info(authorize_payment()).unwrap().ports[0];
    assert_eq!(port.system_label(), "ollama");
}

#[test]
fn model_address_roundtrips() {
    let mut doc = document();
    let port = &mut doc["stages"][0]["ports"][0];
    port["port"] = json!("ChatModel");
    port["system"] = json!("obzenflow_infra::ai::rig::chat_model::RigChatModel");
    port["address"] = json!({"model": {"endpoint": "ollama", "model": "llama3.1:8b"}});
    port["requests"] = json!([{"type":"obzenflow.ai.chat_completion","method":"chat",
        "guarantee":"at_least_once","outcome":{"kind":"recorded_reply"}}]);
    let topology: Topology = serde_json::from_value(doc.clone()).unwrap();
    let port = &topology.stage_info(authorize_payment()).unwrap().ports[0];
    assert_eq!(
        port.address,
        Some(SystemAddress::Model {
            endpoint: part("ollama"),
            model: part("llama3.1:8b"),
        })
    );
    assert_eq!(serde_json::to_value(topology).unwrap(), doc);
}

#[test]
fn system_multiline_row_refused() {
    for system in ["first\nsecond", "first\r\nsecond"] {
        let mut doc = document();
        doc["stages"][0]["ports"][0]["system"] = json!(system);
        assert!(refusal(doc).contains("is not a type name"));
    }
}

#[test]
fn ports_legacy_documents_roundtrip() {
    let mut doc = document();
    doc["stages"][0].as_object_mut().unwrap().remove("ports");
    let topology: Topology = serde_json::from_value(doc.clone()).unwrap();
    assert!(topology.stages().next().unwrap().ports.is_empty());
    assert_eq!(serde_json::to_value(topology).unwrap(), doc);
}

#[test]
fn ports_invalid_replacement_refused() {
    let mut topology: Topology = serde_json::from_value(document()).unwrap();
    let id = authorize_payment();
    let mut stage = topology.stage_info(id).unwrap().clone();
    let copy = stage.ports[0].clone();
    stage.ports.push(copy);
    assert!(matches!(
        topology.replace_stage_info(stage),
        Err(TopologyError::InvalidStagePorts {
            source: PortRowError::DuplicatePort { .. },
            ..
        })
    ));
    assert_eq!(topology.stage_info(id).unwrap().ports.len(), 1);
}

#[test]
fn port_duplicate_name_refused() {
    let mut doc = document();
    let mut second = doc["stages"][0]["ports"][0].clone();
    second["requests"][0]["type"] = json!("payment.refund");
    doc["stages"][0]["ports"]
        .as_array_mut()
        .unwrap()
        .push(second);
    assert!(refusal(doc).contains(
        "Invalid port information for stage authorize_payment (00000000000000000000000001): \
         two ports have the name PaymentGatewayPort"
    ));
}

#[test]
fn requests_duplicate_types_refused() {
    let mut doc = document();
    let mut second = doc["stages"][0]["ports"][0].clone();
    second["port"] = json!("AnotherPort");
    doc["stages"][0]["ports"]
        .as_array_mut()
        .unwrap()
        .push(second);
    assert!(refusal(doc).contains(
        "the stage lists the request type payment.authorize two times, the second time on port \
         AnotherPort"
    ));
}

#[test]
fn fact_type_duplicate_refused() {
    let mut doc = document();
    doc["stages"][0]["ports"][0]["requests"][0]["outcome"]["types"] =
        json!(["payment.authorized", "payment.authorized"]);
    assert!(refusal(doc).contains(
        "the request payment.authorize of port PaymentGatewayPort lists the fact type \
         payment.authorized two times"
    ));
}

#[test]
fn delivery_guarantees_roundtrip() {
    for guarantee in ["at_least_once", "at_most_once", "exactly_once"] {
        let mut doc = document();
        doc["stages"][1]["ports"] = json!([{
            "relation": "delivers", "port": "DigestOutputPort",
            "system": "hn_ai_digest_demo::flow::PostgresDigest", "instance": 2,
            "requests": [{"type": "hn.digest.publish", "method": "publish", "guarantee": guarantee,
                "outcome": {"kind": "recorded_reply"}}]
        }]);
        let topology: Topology = serde_json::from_value(doc.clone()).unwrap();
        assert_eq!(serde_json::to_value(topology).unwrap(), doc);
    }
}

#[test]
fn delivery_domain_facts_refused() {
    let mut doc = document();
    let mut port = doc["stages"][0]["ports"][0].clone();
    port["relation"] = json!("delivers");
    doc["stages"][1]["ports"] = json!([port]);
    assert!(refusal(doc).contains("unknown variant `domain_facts`, expected `recorded_reply`"));
}

#[test]
fn sink_asks_row_refused() {
    let mut doc = document();
    let port = doc["stages"][0]["ports"][0].clone();
    doc["stages"][1]["ports"] = json!([port]);
    assert!(refusal(doc).contains(
        "port PaymentGatewayPort asks its system, and a sink stage cannot have that relation"
    ));
}

#[test]
fn reads_request_with_guarantee_refused() {
    let doc = source_document(json!({ "relation": "reads", "port": "ListDetail",
        "system": "obzenflow_infra::systems::http::api::list_detail::ListDetailApi", "instance": 4,
        "requests": [{"type": "obzenflow.list_detail.read", "method": "read",
            "guarantee": "at_least_once"}] }));
    assert!(refusal(doc).contains("unknown field `guarantee`"));
}

#[test]
fn receives_request_method_refused() {
    let doc = source_document(json!({ "relation": "receives", "port": "Events",
        "system": "obzenflow_infra::web::endpoints::event_ingestion::IngressEvents", "instance": 3,
        "requests": [{"type": "bank.ledger_entry", "method": "receive"}] }));
    assert!(refusal(doc).contains("unknown field `method`"));
}

#[test]
fn row_with_address_roundtrips() {
    let mut doc = document();
    doc["stages"][0]["ports"][0]["address"] = json!({"file": "target/gateway-calls.jsonl"});
    doc["stages"][1]["ports"] = json!([{
        "relation": "delivers", "port": "DigestOutputPort",
        "system": "hn_ai_digest_demo::flow::PostgresDigest", "instance": 2,
        "address": {"database": {"host": "localhost:15432", "database": "obzenflow",
            "schema": "obzenflow_example", "table": "hn_digest_summaries"}},
        "acks": "none",
        "requests": [{"type": "hn.digest.publish", "method": "publish", "guarantee": "at_least_once",
            "outcome": {"kind": "recorded_reply"}}]
    }]);
    doc["stages"].as_array_mut().unwrap().extend([
        json!({ "id": "00000000000000000000000003", "name": "live_tx", "stage_type": "infinite_source",
            "ports": [{ "relation": "receives", "port": "Events",
                "system": "obzenflow_infra::web::endpoints::event_ingestion::IngressEvents", "instance": 3,
                "address": {"route": "POST /api/bank/tx/events"},
                "requests": [{"type": "bank.ledger_entry"}] }] }),
        json!({ "id": "00000000000000000000000004", "name": "hn_stories", "stage_type": "finite_source",
            "ports": [{ "relation": "reads", "port": "ListDetail",
                "system": "obzenflow_infra::systems::http::api::list_detail::ListDetailApi", "instance": 4,
                "address": {"server": "https://hacker-news.firebaseio.com"},
                "requests": [{"type": "obzenflow.list_detail.read", "method": "read"}] }] }),
    ]);
    doc["edges"].as_array_mut().unwrap().extend([
        json!({ "from": "00000000000000000000000003", "to": "00000000000000000000000002", "kind": "forward" }),
        json!({ "from": "00000000000000000000000004", "to": "00000000000000000000000002", "kind": "forward" }),
    ]);
    let topology: Topology = serde_json::from_value(doc.clone()).unwrap();
    let port = &topology.stage_info(authorize_payment()).unwrap().ports[0];
    assert_eq!(
        port.address,
        Some(SystemAddress::File(part("target/gateway-calls.jsonl")))
    );
    assert_eq!(serde_json::to_value(topology).unwrap(), doc);
}

#[test]
fn address_multiline_refused() {
    for address in [
        json!({"file": "first\nsecond"}),
        json!({"route": "POST /first\nsecond"}),
        json!({"model": {"endpoint": "ollama", "model": "first\nsecond"}}),
    ] {
        let mut doc = document();
        doc["stages"][0]["ports"][0]["address"] = address;
        assert!(refusal(doc).contains("is not a part of an address"));
    }
}

#[test]
fn source_row_acks_none_refused() {
    let doc = source_document(json!({ "relation": "reads", "port": "ListDetail",
        "system": "obzenflow_infra::systems::http::api::list_detail::ListDetailApi", "instance": 4,
        "acks": "none" }));
    assert!(refusal(doc).contains("unknown field `acks`"));
}
