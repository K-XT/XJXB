//! 错误契约：20 个变体的错误码、唯一性、单行显示、source 为 None、截断与可定位。

use sc_core::error::{DomainError, InvalidIdKind};
use sc_core::id::{KpId, NodeId, SourceId};
use sc_core::knowledge::{Difficulty, Kp, KpInput, KpType, SourceQuoteInput};

fn node_id(value: u64) -> NodeId {
    NodeId::from_parts(value, [0u8; 10]).expect("node id")
}

fn source_id() -> SourceId {
    SourceId::from_parts(2, [0u8; 10]).expect("source id")
}

fn sample_errors() -> Vec<DomainError> {
    vec![
        DomainError::EmptyField {
            field: "kp.canonical_name",
        },
        DomainError::FieldTooLong {
            field: "kp.canonical_name",
            max: 200,
            actual: 201,
        },
        DomainError::FieldLengthOutOfRange {
            field: "kp.sources[].quote",
            min: 1,
            max: 2_000,
            actual: 0,
        },
        DomainError::InvalidEnumValue {
            field: "kp.kp_type",
            allowed: &["Concept", "Method", "Case", "Tool"],
        },
        DomainError::EmptyCollection {
            field: "kp.sources",
        },
        DomainError::DuplicateReference {
            field: "kp.sources",
            id: source_id(),
        },
        DomainError::AliasEqualsCanonical {
            alias: "增长".to_owned(),
        },
        DomainError::RootHasParent {
            node_id: node_id(1),
        },
        DomainError::ParentMissing {
            node_id: node_id(1),
            parent_id: node_id(2),
        },
        DomainError::SelfParent {
            node_id: node_id(1),
        },
        DomainError::CycleDetected {
            node_id: node_id(1),
            ancestor_id: node_id(2),
            path: vec![node_id(1), node_id(2), node_id(1)],
        },
        DomainError::DuplicateSiblingTitle {
            parent_id: node_id(1),
            title: "python".to_owned(),
        },
        DomainError::DuplicateId {
            entity: "node",
            id: node_id(1).as_ulid(),
            occurrences: 2,
        },
        DomainError::PathMismatch {
            node_id: node_id(1),
        },
        DomainError::DepthExceeded {
            node_id: node_id(1),
            depth: 33,
            max: 32,
        },
        DomainError::InvalidId {
            kind: InvalidIdKind::Charset { position: 3 },
        },
        DomainError::NilIdForbidden { entity: "kp" },
        DomainError::ClockWentBackwards {
            last_ms: 1_000,
            injected_ms: 999,
        },
        DomainError::TimestampOrder {
            field: "kp.updated_at_ms",
        },
        DomainError::TreeTooLarge {
            count: 10_001,
            max: 10_000,
        },
    ]
}

#[test]
fn all_codes_prefix_and_count() {
    let errors = sample_errors();
    assert_eq!(errors.len(), 20);
    for error in &errors {
        assert!(error.code().starts_with("domain."), "{}", error.code());
    }
}

#[test]
fn codes_unique() {
    let mut codes: Vec<&str> = sample_errors().iter().map(|error| error.code()).collect();
    codes.sort_unstable();
    for window in codes.windows(2) {
        assert_ne!(window[0], window[1]);
    }
}

#[test]
fn display_single_line() {
    for error in sample_errors() {
        let rendered = error.to_string();
        assert!(!rendered.contains('\n'), "{rendered}");
        assert!(!rendered.contains('\r'), "{rendered}");
    }
}

#[test]
fn source_is_none() {
    for error in sample_errors() {
        assert!(std::error::Error::source(&error).is_none());
    }
}

#[test]
fn truncation_le_33() {
    let canonical = "a".repeat(33);
    let aliases = ["a".repeat(33)];
    let alias_refs: Vec<&str> = aliases.iter().map(String::as_str).collect();
    let sources = vec![SourceQuoteInput {
        source_id: source_id(),
        quote: "引用",
    }];
    let candidate = KpInput {
        id: KpId::from_parts(1, [0u8; 10]).expect("kp id"),
        canonical_name: &canonical,
        definition: "定义",
        kp_type: KpType::Method,
        difficulty: Difficulty::new(3).expect("difficulty"),
        aliases: &alias_refs,
        tags: &[],
        sources: &sources,
        created_at_ms: 1,
        updated_at_ms: 2,
        version: 0,
    };
    let errors = Kp::validate(&candidate).expect_err("alias equals canonical");
    let error = errors
        .iter()
        .find(|item| item.code() == "domain.alias_equals_canonical")
        .expect("alias error");
    let rendered = error.to_string();
    let fragment = rendered.split("alias=").nth(1).expect("alias fragment");
    assert!(fragment.chars().count() <= 33, "{fragment}");
}

#[test]
fn locatable() {
    for error in sample_errors() {
        let has_field = !error.field().is_empty();
        let has_payload = matches!(
            error,
            DomainError::InvalidId { .. }
                | DomainError::NilIdForbidden { .. }
                | DomainError::ClockWentBackwards { .. }
                | DomainError::TreeTooLarge { .. }
        );
        assert!(has_field || has_payload, "{error:?}");
    }
}
