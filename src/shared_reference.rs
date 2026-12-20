// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Strict intake and local evidence binding for current shared references.

use std::collections::{BTreeMap, BTreeSet};
use std::{fmt, sync::Arc};

pub use filament_contract_model::{
    ArtifactRef, LanguageRef, SemanticProfileRef, SemanticRef, WireRef,
};
use ix_trace_rs::implements;
use serde::Deserialize;
use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

use crate::contracts::{
    MAX_ARRAY_ITEMS, MAX_JSON_BYTES, MAX_JSON_DEPTH, VerificationError, VerificationErrorCode,
    shared_reference::validate_shared_reference_v2,
};

/// Current schema-derived structural types.
pub use crate::contracts::shared_reference::wire_v2;

/// Current shared-reference envelope selector.
pub const ENVELOPE_VERSION: &str = "ix.shared-reference/2-draft";
/// Current artifact-reference selector.
pub const ARTIFACT_VERSION: &str = "ix.artifact-ref/3-draft";
const DEPTH_MARKER: &str = "shared-reference nesting limit exceeded";
const ARRAY_MARKER: &str = "shared-reference array limit exceeded";
const DUPLICATE_MARKER: &str = "duplicate decoded member name";

/// Versions and semantic features the local reader can interpret.
#[derive(Clone, Debug, Default)]
pub struct ReferenceSupport {
    /// Supported versions keyed by artifact wire identity.
    pub wire_versions: BTreeMap<String, BTreeSet<String>>,
    /// Supported editions keyed by language identity.
    pub language_editions: BTreeMap<String, BTreeSet<String>>,
    /// Supported versions keyed by semantic-profile identity.
    pub semantic_profile_versions: BTreeMap<String, BTreeSet<String>>,
    /// Supported decoded semantic feature names.
    pub features: BTreeSet<String>,
}

/// Artifact and exact bytes selected independently of the submitted envelope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactExpectation {
    /// The full reference selected by the caller, including its expected role.
    pub reference: ArtifactRef,
    /// The acquired bytes or `None` when the selected artifact is unavailable.
    pub bytes: Option<Vec<u8>>,
}

/// The expected current reference form and locally selected artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceExpectation {
    /// An artifact envelope.
    Artifact(ArtifactExpectation),
    /// A semantic envelope projecting metadata from its artifact.
    Semantic(ArtifactExpectation),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReferenceKind {
    Artifact,
    Semantic,
}

/// An opaque proof that the strict reader accepted the selected reference and bytes.
#[derive(Clone, Debug)]
pub struct ValidatedSharedReference {
    artifact: ArtifactRef,
    key: Box<[u8]>,
    bytes: Arc<[u8]>,
    kind: ReferenceKind,
}

impl ValidatedSharedReference {
    pub(crate) fn artifact(&self) -> Option<(&ArtifactRef, &[u8])> {
        (self.kind == ReferenceKind::Artifact).then_some((&self.artifact, &self.bytes))
    }

    pub(crate) fn reference_key(&self) -> Option<(&[u8], &str)> {
        (self.kind == ReferenceKind::Artifact).then_some((&self.key, &self.artifact.kind))
    }

    pub(crate) fn artifact_proof(&self) -> Option<(&[u8], &str, &[u8])> {
        self.reference_key()
            .map(|(key, role)| (key, role, self.bytes.as_ref()))
    }
}

type ImmutableKey<'a> = (&'a str, &'a str, &'a str);

fn immutable_key(artifact: &ArtifactRef) -> ImmutableKey<'_> {
    (&artifact.kind, &artifact.authority, &artifact.identity)
}

pub(crate) fn artifact_identity(reference: &Value) -> Result<ImmutableKey<'_>, VerificationError> {
    Ok((
        string_at(reference, "/value/kind")?,
        string_at(reference, "/value/authority")?,
        string_at(reference, "/value/identity")?,
    ))
}

fn compare_observations(
    prior: (&WireRef, &[u8]),
    current: (&WireRef, &[u8]),
    identity: ImmutableKey<'_>,
) -> Result<(), VerificationError> {
    if prior != current {
        return Err(refusal(
            VerificationErrorCode::IdentityContentConflict,
            "one immutable artifact selection names conflicting wire or bytes",
        )
        .with_context("kind", identity.0)
        .with_context("authority", identity.1)
        .with_context("identity", identity.2));
    }
    Ok(())
}

#[implements("FR-016-AC-8")]
pub(crate) fn validate_proof_consistency<'a>(
    proofs: impl IntoIterator<Item = &'a ValidatedSharedReference>,
) -> Result<(), VerificationError> {
    let mut observations = BTreeMap::new();
    for proof in proofs {
        let key = immutable_key(&proof.artifact);
        let current = (&proof.artifact.wire, proof.bytes.as_ref());
        match observations.entry(key) {
            std::collections::btree_map::Entry::Occupied(prior) => {
                compare_observations(*prior.get(), current, key)?;
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(current);
            }
        }
    }
    Ok(())
}

fn encode_reference_key(artifact: &ArtifactRef) -> Result<Vec<u8>, VerificationError> {
    // Struct fields have fixed serialization order and the IR type stores
    // features as a decoded BTreeSet. This key is only for reference equality.
    serde_json::to_vec(artifact)
        .map_err(|error| refusal(VerificationErrorCode::InvalidWire, error.to_string()))
}

#[implements("FR-016-AC-4")]
pub(crate) fn reference_key(reference: &Value) -> Result<Vec<u8>, VerificationError> {
    decode_artifact_reference(reference).and_then(|artifact| encode_reference_key(&artifact))
}

pub(crate) fn reference_matches(left: &Value, right: &Value) -> Result<bool, VerificationError> {
    Ok(decode_artifact_reference(left)? == decode_artifact_reference(right)?)
}

pub(crate) fn reference_sequence_matches(
    left: &Value,
    right: &Value,
) -> Result<bool, VerificationError> {
    let left = left.as_array().ok_or_else(invalid_wire)?;
    let right = right.as_array().ok_or_else(invalid_wire)?;
    if left.len() != right.len() {
        return Ok(false);
    }
    for (left, right) in left.iter().zip(right) {
        if !reference_matches(left, right)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn decode_artifact_reference(reference: &Value) -> Result<ArtifactRef, VerificationError> {
    if reference.as_object().is_none_or(|value| value.len() != 3)
        || reference["wireVersion"] != ENVELOPE_VERSION
        || reference["kind"] != "artifact"
    {
        return Err(invalid_wire());
    }
    ArtifactRef::deserialize(&reference["value"]).map_err(|_| invalid_wire())
}

#[derive(Debug)]
struct ObservedArtifact {
    wire: WireRef,
    bytes: Arc<[u8]>,
}

/// Stateful strict reader that detects immutable identity conflicts across inputs.
#[derive(Debug)]
pub struct SharedReferenceReader {
    support: ReferenceSupport,
    observed: BTreeMap<(String, String, String), ObservedArtifact>,
}

impl SharedReferenceReader {
    /// Creates a reader with the caller's explicit support registry.
    #[must_use]
    pub fn new(support: ReferenceSupport) -> Self {
        Self {
            support,
            observed: BTreeMap::new(),
        }
    }

    /// Reads an artifact or semantic envelope and binds it to the selected local bytes.
    ///
    /// # Errors
    /// Returns a typed wire, selection, or evidence-binding refusal.
    #[implements(
        "FR-016-AC-1",
        "FR-016-AC-2",
        "FR-016-AC-3",
        "FR-016-AC-5",
        "FR-016-AC-6"
    )]
    pub fn read(
        &mut self,
        bytes: &[u8],
        expectation: &ReferenceExpectation,
    ) -> Result<ValidatedSharedReference, VerificationError> {
        let value = parse_strict_bounded_json(bytes)?;
        let (kind, artifact) = decode_reference(&value)?;
        let (expected_kind, expected) = match expectation {
            ReferenceExpectation::Artifact(expected) => (ReferenceKind::Artifact, expected),
            ReferenceExpectation::Semantic(expected) => (ReferenceKind::Semantic, expected),
        };
        self.check_support(&artifact)?;
        if artifact.kind != expected.reference.kind {
            return Err(refusal(
                VerificationErrorCode::WrongArtifactRole,
                "artifact role differs from the expected role",
            )
            .with_context("expected_role", &expected.reference.kind)
            .with_context("actual_role", &artifact.kind));
        }
        if kind != expected_kind || artifact != expected.reference {
            return Err(refusal(
                VerificationErrorCode::IdentityMismatch,
                "reference differs from the locally selected reference",
            ));
        }
        let local = expected.bytes.as_deref().ok_or_else(|| {
            refusal(
                VerificationErrorCode::Stale,
                "selected artifact is unavailable locally",
            )
        })?;
        let key = encode_reference_key(&artifact)?.into_boxed_slice();
        let bytes = self.observe(&artifact, local)?;
        Ok(ValidatedSharedReference {
            artifact,
            key,
            bytes,
            kind,
        })
    }

    fn check_support(&self, artifact: &ArtifactRef) -> Result<(), VerificationError> {
        require_supported_version(
            &self.support.wire_versions,
            &artifact.wire.identity,
            &artifact.wire.version,
            "artifact wire",
        )?;
        if let Some(language) = &artifact.language {
            require_supported_version(
                &self.support.language_editions,
                &language.identity,
                &language.edition,
                "language",
            )?;
        }
        if let Some(profile) = &artifact.semantic_profile {
            require_supported_version(
                &self.support.semantic_profile_versions,
                &profile.identity,
                &profile.version,
                "semantic profile",
            )?;
        }
        if let Some(feature) = artifact
            .required_features
            .difference(&self.support.features)
            .next()
        {
            return Err(refusal(
                VerificationErrorCode::UnknownRequiredFeature,
                "required feature is unsupported",
            )
            .with_context("feature", feature));
        }
        Ok(())
    }

    fn observe(
        &mut self,
        artifact: &ArtifactRef,
        bytes: &[u8],
    ) -> Result<Arc<[u8]>, VerificationError> {
        let key = immutable_key(artifact);
        let owned = (key.0.to_owned(), key.1.to_owned(), key.2.to_owned());
        match self.observed.entry(owned) {
            std::collections::btree_map::Entry::Occupied(entry) => {
                let prior = entry.get();
                compare_observations((&prior.wire, &prior.bytes), (&artifact.wire, bytes), key)?;
                Ok(Arc::clone(&prior.bytes))
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                let bytes: Arc<[u8]> = Arc::from(bytes);
                entry.insert(ObservedArtifact {
                    wire: artifact.wire.clone(),
                    bytes: Arc::clone(&bytes),
                });
                Ok(bytes)
            }
        }
    }
}

fn decode_reference(value: &Value) -> Result<(ReferenceKind, ArtifactRef), VerificationError> {
    let version = string_at(value, "/wireVersion")?;
    if version != ENVELOPE_VERSION {
        return Err(refusal(
            VerificationErrorCode::UnsupportedReferenceVersion,
            "unsupported shared-reference envelope version",
        )
        .with_context("wire_version", version));
    }
    let (kind, artifact_value) = match string_at(value, "/kind")? {
        "artifact" => (ReferenceKind::Artifact, &value["value"]),
        "semantic" => (ReferenceKind::Semantic, &value["value"]["artifact"]),
        _ => return Err(invalid_wire()),
    };
    let ref_version = string_at(artifact_value, "/refVersion")?;
    if ref_version != ARTIFACT_VERSION {
        return Err(refusal(
            VerificationErrorCode::UnsupportedReferenceVersion,
            "unsupported artifact-reference version",
        )
        .with_context("ref_version", ref_version));
    }
    validate_shared_reference_v2(value)?;
    let artifact = match kind {
        ReferenceKind::Artifact => ArtifactRef::deserialize(artifact_value),
        ReferenceKind::Semantic => {
            SemanticRef::deserialize(&value["value"]).map(|semantic| semantic.artifact().clone())
        }
    }
    .map_err(|error| refusal(VerificationErrorCode::InvalidWire, error.to_string()))?;
    Ok((kind, artifact))
}

fn require_supported_version(
    supported: &BTreeMap<String, BTreeSet<String>>,
    identity: &str,
    version: &str,
    label: &str,
) -> Result<(), VerificationError> {
    if supported
        .get(identity)
        .is_some_and(|versions| versions.contains(version))
    {
        Ok(())
    } else {
        Err(refusal(
            VerificationErrorCode::UnsupportedReferenceVersion,
            format!("unsupported {label} identity or version"),
        )
        .with_context("identity", identity)
        .with_context("version", version))
    }
}

/// Parses one bounded JSON document while rejecting duplicate decoded object keys.
///
/// The object map is built only after every decoded key in that object is known
/// to be unique. Escape-equivalent spellings therefore cannot overwrite one another.
///
/// # Errors
/// Returns `invalid_wire` for malformed JSON or duplicate keys and preserves
/// the configured document, nesting, and array resource-limit codes.
#[implements("FR-016-AC-3")]
pub fn parse_strict_bounded_json(bytes: &[u8]) -> Result<Value, VerificationError> {
    if bytes.len() > MAX_JSON_BYTES {
        return Err(refusal(
            VerificationErrorCode::JsonDocumentTooLarge,
            "serialized JSON exceeds 16 MiB",
        ));
    }
    reject_unrepresentable_integer_tokens(bytes)?;
    let failure = std::cell::Cell::new(VerificationErrorCode::InvalidWire);
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    // StrictSeed applies the contract depth limit before entering each value.
    deserializer.disable_recursion_limit();
    let value = StrictSeed {
        depth: 0,
        failure: &failure,
    }
    .deserialize(&mut deserializer)
    .map_err(|error| refusal(failure.get(), error.to_string()))?;
    deserializer
        .end()
        .map_err(|error| refusal(VerificationErrorCode::InvalidWire, error.to_string()))?;
    Ok(value)
}

#[derive(Clone, Copy)]
struct StrictSeed<'a> {
    depth: usize,
    failure: &'a std::cell::Cell<VerificationErrorCode>,
}

impl<'de> DeserializeSeed<'de> for StrictSeed<'_> {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        if self.depth > MAX_JSON_DEPTH {
            self.failure.set(VerificationErrorCode::JsonNestingTooDeep);
            return Err(serde::de::Error::custom(DEPTH_MARKER));
        }
        deserializer.deserialize_any(StrictVisitor(self))
    }
}

struct StrictVisitor<'a>(StrictSeed<'a>);

impl<'a> StrictSeed<'a> {
    fn child(self) -> StrictSeed<'a> {
        Self {
            depth: self.depth + 1,
            ..self
        }
    }
}

impl<'de> Visitor<'de> for StrictVisitor<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("one bounded JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(value)))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(value)))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("non-finite JSON number"))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Value::String(value))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        self.0.deserialize(deserializer)
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut values = Vec::new();
        while let Some(value) = sequence.next_element_seed(self.0.child())? {
            if values.len() == MAX_ARRAY_ITEMS {
                self.0.failure.set(VerificationErrorCode::JsonArrayTooLarge);
                return Err(serde::de::Error::custom(ARRAY_MARKER));
            }
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A>(self, mut object: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut seen = BTreeSet::new();
        let mut fields = Vec::new();
        while let Some(key) = object.next_key::<String>()? {
            if !seen.insert(key.clone()) {
                return Err(serde::de::Error::custom(format!(
                    "{DUPLICATE_MARKER}: {key:?}"
                )));
            }
            let value = object.next_value_seed(self.0.child())?;
            fields.push((key, value));
        }
        Ok(Value::Object(fields.into_iter().collect::<Map<_, _>>()))
    }
}

fn reject_unrepresentable_integer_tokens(bytes: &[u8]) -> Result<(), VerificationError> {
    let mut index = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if byte == b'"' {
            in_string = true;
            index += 1;
            continue;
        }
        if byte == b'-' || byte.is_ascii_digit() {
            let start = index;
            index += 1;
            while index < bytes.len()
                && !matches!(
                    bytes[index],
                    b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}' | b':'
                )
            {
                index += 1;
            }
            let token = std::str::from_utf8(&bytes[start..index]).map_err(|_| invalid_wire())?;
            if !token.bytes().any(|part| matches!(part, b'.' | b'e' | b'E')) {
                let exact = if token.starts_with('-') {
                    token.parse::<i64>().is_ok()
                } else {
                    token.parse::<u64>().is_ok()
                };
                if !exact {
                    return Err(invalid_wire().with_context("integer", token));
                }
            }
            continue;
        }
        index += 1;
    }
    Ok(())
}

fn string_at<'a>(value: &'a Value, pointer: &str) -> Result<&'a str, VerificationError> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(invalid_wire)
}

fn refusal(code: VerificationErrorCode, message: impl Into<Box<str>>) -> VerificationError {
    VerificationError::new(code, message)
}

fn invalid_wire() -> VerificationError {
    refusal(
        VerificationErrorCode::InvalidWire,
        "shared-reference wire value is malformed",
    )
}
