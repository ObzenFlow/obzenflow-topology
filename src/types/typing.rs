// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

//! The `typing` module holds the declared types of stages and edges. The topology validation and
//! traversal do not read these types.

use serde::{Deserialize, Serialize};

/// `TypeHintInfo` is the declared type at one position, such as the input of a stage or the
/// payload of an edge. It is `Unspecified` when there is no declaration, `Exact` for one raw type
/// name or `Mixed` for a set of type names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeHintInfo {
    Unspecified,
    Exact { name: String },
    Mixed { names: Vec<String> },
}

/// `display_type_set` returns the type names as one name, or as a set such as
/// `{ A | B }`, in their first order and with no repeats.
pub fn display_type_set<S: AsRef<str>>(names: &[S]) -> Option<String> {
    let mut seen = std::collections::HashSet::new();
    let names: Vec<_> = names
        .iter()
        .map(|name| name.as_ref().trim())
        .filter(|name| !name.is_empty() && seen.insert(*name))
        .collect();
    match names.as_slice() {
        [] => None,
        [name] => Some((*name).to_owned()),
        _ => Some(format!("{{ {} }}", names.join(" | "))),
    }
}

impl TypeHintInfo {
    /// `TypeHintInfo::exact` builds a hint for one exact type.
    pub fn exact(name: impl Into<String>) -> Self {
        Self::Exact { name: name.into() }
    }

    /// `TypeHintInfo::mixed` builds a hint for a set of types.
    pub fn mixed<I>(names: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        Self::Mixed {
            names: names.into_iter().map(Into::into).collect(),
        }
    }

    /// `TypeHintInfo::display_name` returns the type name for display, with no module paths, or
    /// a set of types as `{ A | B }`. It does not remove the module path of a member of a set when
    /// another member has the same short name.
    pub fn display_name(&self) -> Option<String> {
        match self {
            TypeHintInfo::Exact { name } => Some(format_display_name(name)),
            TypeHintInfo::Mixed { names } => {
                let mut seen = std::collections::HashSet::new();
                let members: Vec<_> = names
                    .iter()
                    .map(|s| s.trim())
                    .filter(|name| !name.is_empty() && seen.insert(*name))
                    .collect();
                let labels: Vec<_> = members
                    .iter()
                    .map(|name| format_display_name(name))
                    .collect();
                let mut counts = std::collections::HashMap::new();
                for label in &labels {
                    *counts.entry(label.as_str()).or_insert(0usize) += 1;
                }
                let labels: Vec<_> = members
                    .iter()
                    .zip(&labels)
                    .map(|(name, label)| {
                        if counts[label.as_str()] > 1 {
                            *name
                        } else {
                            label.as_str()
                        }
                    })
                    .collect();
                display_type_set(&labels)
            }
            TypeHintInfo::Unspecified => None,
        }
    }
}

/// `StageTypingInfo` is the typing contract of a stage, with one `TypeHintInfo` at each position.
/// A position with no declared type is `Unspecified`, such as the input of a source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageTypingInfo {
    pub input_type: TypeHintInfo,
    pub output_type: TypeHintInfo,
    pub boundary_in_type: TypeHintInfo,
    pub boundary_out_type: TypeHintInfo,
    pub reference_type: TypeHintInfo,
    pub stream_type: TypeHintInfo,
    pub is_placeholder: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder_message: Option<String>,
}

impl StageTypingInfo {
    /// `StageTypingInfo::empty` builds a contract with no declared types and no placeholder.
    pub fn empty() -> Self {
        Self {
            input_type: TypeHintInfo::Unspecified,
            output_type: TypeHintInfo::Unspecified,
            boundary_in_type: TypeHintInfo::Unspecified,
            boundary_out_type: TypeHintInfo::Unspecified,
            reference_type: TypeHintInfo::Unspecified,
            stream_type: TypeHintInfo::Unspecified,
            is_placeholder: false,
            placeholder_message: None,
        }
    }
}

/// `EdgeTypingInfo` is the payload type of one edge. `Topology::derive_edge_typings` derives it
/// from the typing contracts and the join metadata of the stages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeTypingInfo {
    pub role: EdgeTypingRole,
    pub label_source: EdgeTypingLabelSource,
    pub payload_type: TypeHintInfo,
}

impl EdgeTypingInfo {
    pub fn new(
        role: EdgeTypingRole,
        label_source: EdgeTypingLabelSource,
        payload_type: TypeHintInfo,
    ) -> Self {
        Self {
            role,
            label_source,
            payload_type,
        }
    }
}

/// `EdgeTypingRole` is the input of the downstream stage that an edge enters, such as the stream
/// input of a join.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeTypingRole {
    Input,
    Reference,
    Stream,
}

/// `EdgeTypingLabelSource` is the contract position from which `Topology::derive_edge_typings`
/// takes the payload type of an edge, such as the output of the upstream stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeTypingLabelSource {
    UpstreamOutputType,
    DownstreamInputType,
    DownstreamReferenceType,
    DownstreamStreamType,
}

fn format_display_name(name: &str) -> String {
    strip_rust_path_qualifiers(name)
}

fn strip_rust_path_qualifiers(name: &str) -> String {
    let mut result = String::new();
    let mut token = String::new();

    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == ':' {
            token.push(ch);
        } else {
            push_final_path_segment(&mut result, &token);
            token.clear();
            result.push(ch);
        }
    }
    push_final_path_segment(&mut result, &token);

    result
}

fn push_final_path_segment(result: &mut String, token: &str) {
    if token.is_empty() {
        return;
    }

    result.push_str(token.rsplit("::").next().unwrap_or(token));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_name_strips_path_qualifiers() {
        let hint = TypeHintInfo::exact("product_catalog::domain::EnrichedOrder");
        assert_eq!(hint.display_name().as_deref(), Some("EnrichedOrder"));
    }

    #[test]
    fn display_name_preserves_pascal_case() {
        let hint = TypeHintInfo::exact("EnrichedOrderWithPromo");
        assert_eq!(
            hint.display_name().as_deref(),
            Some("EnrichedOrderWithPromo")
        );
    }

    #[test]
    fn display_name_preserves_generics() {
        let hint = TypeHintInfo::exact("Vec<OrderEvent>");
        assert_eq!(hint.display_name().as_deref(), Some("Vec<OrderEvent>"));
    }

    #[test]
    fn display_name_preserves_acronyms() {
        let hint = TypeHintInfo::exact("HTTPRequest");
        assert_eq!(hint.display_name().as_deref(), Some("HTTPRequest"));
    }

    #[test]
    fn display_name_strips_paths_inside_generics() {
        let hint = TypeHintInfo::exact("Vec<product_catalog::domain::OrderEvent>");
        assert_eq!(hint.display_name().as_deref(), Some("Vec<OrderEvent>"));
    }

    #[test]
    fn display_name_unspecified_returns_none() {
        assert_eq!(TypeHintInfo::Unspecified.display_name(), None);
    }

    #[test]
    fn display_name_mixed_returns_member_set() {
        let hint = TypeHintInfo::mixed(["orders::OrderPlaced", "Vec<orders::OrderCancelled>"]);
        assert_eq!(
            hint.display_name().as_deref(),
            Some("{ OrderPlaced | Vec<OrderCancelled> }")
        );
    }

    #[test]
    fn mixed_colliding_names_preserve_qualification() {
        let hint = TypeHintInfo::mixed([
            "left::Fault",
            "right::Fault",
            "right::Fault",
            "app::Result<A, B>",
        ]);
        assert_eq!(
            hint.display_name().as_deref(),
            Some("{ left::Fault | right::Fault | Result<A, B> }")
        );
    }

    #[test]
    fn type_hint_info_round_trips_via_serde() {
        for hint in [
            TypeHintInfo::Unspecified,
            TypeHintInfo::exact("Foo::Bar"),
            TypeHintInfo::mixed(["Foo::Bar", "Foo::Baz"]),
        ] {
            let json = serde_json::to_string(&hint).unwrap();
            let back: TypeHintInfo = serde_json::from_str(&json).unwrap();
            assert_eq!(back, hint);
        }
    }

    #[test]
    fn mixed_hint_without_names_refused() {
        assert!(serde_json::from_str::<TypeHintInfo>(r#"{"kind":"mixed"}"#).is_err());
    }

    #[test]
    fn stage_typing_info_round_trips_with_defaults() {
        let info = StageTypingInfo {
            input_type: TypeHintInfo::Unspecified,
            output_type: TypeHintInfo::exact("Foo"),
            boundary_in_type: TypeHintInfo::Unspecified,
            boundary_out_type: TypeHintInfo::Unspecified,
            reference_type: TypeHintInfo::exact("Bar"),
            stream_type: TypeHintInfo::exact("Baz"),
            is_placeholder: false,
            placeholder_message: None,
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(!json.contains("placeholder_message"));
        let back: StageTypingInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back, info);
    }

    #[test]
    fn edge_typing_round_trips_with_snake_case_enums() {
        let typing = EdgeTypingInfo::new(
            EdgeTypingRole::Stream,
            EdgeTypingLabelSource::DownstreamStreamType,
            TypeHintInfo::exact("OrderEvent"),
        );
        let json = serde_json::to_string(&typing).unwrap();
        assert!(json.contains("\"role\":\"stream\""));
        assert!(json.contains("\"label_source\":\"downstream_stream_type\""));
        let back: EdgeTypingInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back, typing);
    }
}
