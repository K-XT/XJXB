//! SC-A9-1…SC-A9-5：知识点字段规则、归一化、来源边界与多错聚合。

use sc_core::error::{DomainError, ValidationErrors};
use sc_core::id::{KpId, SourceId};
use sc_core::knowledge::{
    Difficulty, Kp, KpInput, KpType, MAX_ALIASES, MAX_CANONICAL_NAME_CHARS, MAX_DEFINITION_CHARS,
    MAX_QUOTE_CHARS, MAX_SOURCES_PER_KP, MAX_TAGS, SourceQuoteInput,
};

fn kp_id() -> KpId {
    KpId::from_parts(1, [0u8; 10]).expect("kp id")
}

fn source_id(timestamp: u64) -> SourceId {
    SourceId::from_parts(timestamp, [0u8; 10]).expect("source id")
}

fn single_source() -> Vec<SourceQuoteInput<'static>> {
    vec![SourceQuoteInput {
        source_id: source_id(2),
        quote: "第一章：增长假设",
    }]
}

fn input<'a>(
    canonical_name: &'a str,
    definition: &'a str,
    aliases: &'a [&'a str],
    tags: &'a [&'a str],
    sources: &'a [SourceQuoteInput<'a>],
) -> KpInput<'a> {
    KpInput {
        id: kp_id(),
        canonical_name,
        definition,
        kp_type: KpType::Method,
        difficulty: Difficulty::new(3).expect("difficulty"),
        aliases,
        tags,
        sources,
        created_at_ms: 1_731_000_000_000,
        updated_at_ms: 1_731_000_060_000,
        version: 0,
    }
}

fn first_error<'a>(errors: &'a ValidationErrors, code: &str) -> &'a DomainError {
    errors
        .iter()
        .find(|error| error.code() == code)
        .expect("error with code")
}

#[test]
fn empty_canonical_name() {
    let sources = single_source();
    for value in ["", "   ", "\t\n"] {
        let candidate = input(value, "定义", &[], &[], &sources);
        let errors = Kp::validate(&candidate).expect_err("must fail");
        assert_eq!(
            first_error(&errors, "domain.empty_field"),
            &DomainError::EmptyField {
                field: "kp.canonical_name"
            }
        );
    }
}

#[test]
fn blank_definition() {
    let sources = single_source();
    let candidate = input("增长黑客", "  ", &[], &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.empty_field"),
        &DomainError::EmptyField {
            field: "kp.definition"
        }
    );
}

#[test]
fn canonical_name_len_200_ok() {
    let sources = single_source();
    let name = "名".repeat(MAX_CANONICAL_NAME_CHARS);
    let candidate = input(&name, "定义", &[], &[], &sources);
    assert!(Kp::validate(&candidate).is_ok());
}

#[test]
fn canonical_name_len_201_err() {
    let sources = single_source();
    let name = "名".repeat(MAX_CANONICAL_NAME_CHARS + 1);
    let candidate = input(&name, "定义", &[], &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.field_too_long"),
        &DomainError::FieldTooLong {
            field: "kp.canonical_name",
            max: MAX_CANONICAL_NAME_CHARS,
            actual: MAX_CANONICAL_NAME_CHARS + 1,
        }
    );
}

#[test]
fn kp_type_all_legal() {
    for (text, expected) in [
        ("Concept", KpType::Concept),
        ("Method", KpType::Method),
        ("Case", KpType::Case),
        ("Tool", KpType::Tool),
    ] {
        assert_eq!(KpType::parse(text).expect("legal"), expected);
        assert_eq!(expected.as_str(), text);
    }
}

#[test]
fn kp_type_illegal() {
    for text in ["", "概念", "Other", "concept"] {
        assert_eq!(
            KpType::parse(text).expect_err("illegal"),
            DomainError::InvalidEnumValue {
                field: "kp.kp_type",
                allowed: &["Concept", "Method", "Case", "Tool"],
            }
        );
    }
}

#[test]
fn difficulty_bounds() {
    assert_eq!(Difficulty::new(1).expect("min").value(), 1);
    assert_eq!(Difficulty::new(5).expect("max").value(), 5);
    for value in [0u8, 6, 255] {
        assert_eq!(
            Difficulty::new(value).expect_err("out of range"),
            DomainError::InvalidEnumValue {
                field: "kp.difficulty",
                allowed: &["1", "2", "3", "4", "5"],
            }
        );
    }
}

#[test]
fn alias_normalization() {
    let sources = single_source();
    let aliases = [" 增长 ", "GROWTH", "growth", ""];
    let candidate = input("增长黑客", "定义", &aliases, &[], &sources);
    let kp = Kp::try_new(candidate).expect("valid");
    assert_eq!(kp.aliases(), ["growth", "增长"]);
}

#[test]
fn tag_normalization() {
    let sources = single_source();
    let bad_tags = ["", "  "];
    let candidate = input("增长黑客", "定义", &[], &bad_tags, &sources);
    let errors = Kp::validate(&candidate).expect_err("empty tag");
    assert_eq!(
        first_error(&errors, "domain.empty_field"),
        &DomainError::EmptyField { field: "kp.tags[]" }
    );

    let tags = [" AI ", " Machine   Learning "];
    let candidate = input("增长黑客", "定义", &[], &tags, &sources);
    let kp = Kp::try_new(candidate).expect("valid");
    let normalized: Vec<&str> = kp.tags().iter().map(|tag| tag.as_str()).collect();
    assert_eq!(normalized, ["ai", "machine learning"]);
}

#[test]
fn alias_equals_canonical() {
    let sources = single_source();
    let aliases = [" 增长 "];
    let candidate = input("增长", "定义", &aliases, &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.alias_equals_canonical"),
        &DomainError::AliasEqualsCanonical {
            alias: "增长".to_owned()
        }
    );
}

#[test]
fn sources_empty() {
    let candidate = input("增长黑客", "定义", &[], &[], &[]);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.empty_collection"),
        &DomainError::EmptyCollection {
            field: "kp.sources"
        }
    );
}

#[test]
fn quote_length_bounds() {
    for length in [0usize, 1, MAX_QUOTE_CHARS, MAX_QUOTE_CHARS + 1] {
        let quote = "引".repeat(length);
        let sources = vec![SourceQuoteInput {
            source_id: source_id(2),
            quote: &quote,
        }];
        let candidate = input("增长黑客", "定义", &[], &[], &sources);
        let result = Kp::validate(&candidate);
        if (1..=MAX_QUOTE_CHARS).contains(&length) {
            assert!(result.is_ok(), "length {length}");
        } else {
            let errors = result.expect_err("must fail");
            assert_eq!(
                first_error(&errors, "domain.field_length_out_of_range"),
                &DomainError::FieldLengthOutOfRange {
                    field: "kp.sources[].quote",
                    min: 1,
                    max: MAX_QUOTE_CHARS,
                    actual: length,
                }
            );
        }
    }
}

#[test]
fn duplicate_source_id() {
    let sources = vec![
        SourceQuoteInput {
            source_id: source_id(2),
            quote: "引用一",
        },
        SourceQuoteInput {
            source_id: source_id(2),
            quote: "引用二",
        },
    ];
    let candidate = input("增长黑客", "定义", &[], &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.duplicate_reference"),
        &DomainError::DuplicateReference {
            field: "kp.sources",
            id: source_id(2),
        }
    );
}

#[test]
fn multi_error_and_limits() {
    let candidate = input("", "", &[], &[], &[]);
    let errors = Kp::validate(&candidate).expect_err("must fail");
    assert_eq!(errors.len(), 3, "canonical+definition+sources");

    let sources = single_source();
    let too_long_definition = "定".repeat(MAX_DEFINITION_CHARS + 1);
    let candidate = input("增长黑客", &too_long_definition, &[], &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("definition too long");
    assert_eq!(
        first_error(&errors, "domain.field_too_long"),
        &DomainError::FieldTooLong {
            field: "kp.definition",
            max: MAX_DEFINITION_CHARS,
            actual: MAX_DEFINITION_CHARS + 1,
        }
    );

    let aliases: Vec<String> = (0..=MAX_ALIASES)
        .map(|index| format!("alias{index}"))
        .collect();
    let alias_refs: Vec<&str> = aliases.iter().map(String::as_str).collect();
    let candidate = input("增长黑客", "定义", &alias_refs, &[], &sources);
    let errors = Kp::validate(&candidate).expect_err("too many aliases");
    assert!(errors.contains_code("domain.field_too_long"));

    let tags: Vec<String> = (0..=MAX_TAGS).map(|index| format!("tag{index}")).collect();
    let tag_refs: Vec<&str> = tags.iter().map(String::as_str).collect();
    let candidate = input("增长黑客", "定义", &[], &tag_refs, &sources);
    let errors = Kp::validate(&candidate).expect_err("too many tags");
    assert!(errors.contains_code("domain.field_too_long"));

    let many_sources: Vec<SourceQuoteInput<'_>> = (0..=MAX_SOURCES_PER_KP)
        .map(|index| SourceQuoteInput {
            source_id: source_id(100 + index as u64),
            quote: "引用",
        })
        .collect();
    let candidate = input("增长黑客", "定义", &[], &[], &many_sources);
    let errors = Kp::validate(&candidate).expect_err("too many sources");
    assert!(errors.contains_code("domain.field_too_long"));

    let mut candidate = input("增长黑客", "定义", &[], &[], &sources);
    candidate.updated_at_ms = candidate.created_at_ms - 1;
    let errors = Kp::validate(&candidate).expect_err("time order");
    assert_eq!(
        first_error(&errors, "domain.timestamp_order"),
        &DomainError::TimestampOrder {
            field: "kp.updated_at_ms"
        }
    );
}
