// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2025-2026 ObzenFlow Contributors
// https://obzenflow.dev

use super::PortRowError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// `PortName` is the name of a port, such as `PaymentGatewayPort`. It is not empty, has no
/// control character and has no space at its start or end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PortName {
    name: String,
}

impl PortName {
    /// `PortName::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for PortName {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_one_line(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidPortName { value: name })
        }
    }
}

impl TryFrom<&str> for PortName {
    type Error = PortRowError;

    fn try_from(name: &str) -> Result<Self, PortRowError> {
        Self::try_from(name.to_owned())
    }
}

impl From<PortName> for String {
    fn from(port: PortName) -> Self {
        port.name
    }
}

impl AsRef<str> for PortName {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for PortName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// `TypeName` is the name of the type of a system, as `std::any::type_name` writes it. It is
/// not empty, has no control character and has no space at its start or end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TypeName {
    name: String,
}

impl TypeName {
    /// `TypeName::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for TypeName {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_one_line(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidTypeName { value: name })
        }
    }
}

impl TryFrom<&str> for TypeName {
    type Error = PortRowError;

    fn try_from(name: &str) -> Result<Self, PortRowError> {
        Self::try_from(name.to_owned())
    }
}

impl From<TypeName> for String {
    fn from(system: TypeName) -> Self {
        system.name
    }
}

impl AsRef<str> for TypeName {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for TypeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// `MethodName` is the name of a method of a port, such as `authorize`. It is not empty, has
/// no control character and has no space at its start or end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct MethodName {
    name: String,
}

impl MethodName {
    /// `MethodName::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for MethodName {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_one_line(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidMethodName { value: name })
        }
    }
}

impl TryFrom<&str> for MethodName {
    type Error = PortRowError;

    fn try_from(name: &str) -> Result<Self, PortRowError> {
        Self::try_from(name.to_owned())
    }
}

impl From<MethodName> for String {
    fn from(method: MethodName) -> Self {
        method.name
    }
}

impl AsRef<str> for MethodName {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for MethodName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// `EventType` is the event type of a fact or of a received event, such as
/// `payment.authorized`. It is not empty, has no control character and has no space at its
/// start or end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EventType {
    name: String,
}

impl EventType {
    /// `EventType::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for EventType {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_one_line(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidEventType { value: name })
        }
    }
}

impl TryFrom<&str> for EventType {
    type Error = PortRowError;

    fn try_from(name: &str) -> Result<Self, PortRowError> {
        Self::try_from(name.to_owned())
    }
}

impl From<EventType> for String {
    fn from(event_type: EventType) -> Self {
        event_type.name
    }
}

impl AsRef<str> for EventType {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// `EffectType` is the type of a request, such as `payment.authorize`. It has one or more parts
/// with a dot between them, and it is at most 255 bytes. Each part starts with an ASCII letter or
/// `_`, has only ASCII letters, digits and `_`, and is at most 64 bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EffectType {
    name: String,
}

impl EffectType {
    /// `EffectType::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl TryFrom<String> for EffectType {
    type Error = PortRowError;

    fn try_from(name: String) -> Result<Self, PortRowError> {
        if is_effect_type(&name) {
            Ok(Self { name })
        } else {
            Err(PortRowError::InvalidEffectType { value: name })
        }
    }
}

impl TryFrom<&str> for EffectType {
    type Error = PortRowError;

    fn try_from(name: &str) -> Result<Self, PortRowError> {
        Self::try_from(name.to_owned())
    }
}

impl From<EffectType> for String {
    fn from(effect_type: EffectType) -> Self {
        effect_type.name
    }
}

impl AsRef<str> for EffectType {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for EffectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// `AddressPart` is one part of a `SystemAddress`, such as a host, a table or a model. It is
/// not empty, has no control character and has no space at its start or end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AddressPart {
    part: String,
}

impl AddressPart {
    /// `AddressPart::as_str` returns the value as text.
    pub fn as_str(&self) -> &str {
        &self.part
    }
}

impl TryFrom<String> for AddressPart {
    type Error = PortRowError;

    fn try_from(part: String) -> Result<Self, PortRowError> {
        if is_one_line(&part) {
            Ok(Self { part })
        } else {
            Err(PortRowError::InvalidAddressPart { value: part })
        }
    }
}

impl TryFrom<&str> for AddressPart {
    type Error = PortRowError;

    fn try_from(part: &str) -> Result<Self, PortRowError> {
        Self::try_from(part.to_owned())
    }
}

impl From<AddressPart> for String {
    fn from(address_part: AddressPart) -> Self {
        address_part.part
    }
}

impl AsRef<str> for AddressPart {
    fn as_ref(&self) -> &str {
        &self.part
    }
}

impl fmt::Display for AddressPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.part)
    }
}

fn is_one_line(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn is_effect_type(value: &str) -> bool {
    value.len() <= 255
        && value.split('.').all(|part| {
            let bytes = part.as_bytes();
            bytes.len() <= 64
                && bytes
                    .first()
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                && bytes
                    .iter()
                    .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        })
}
