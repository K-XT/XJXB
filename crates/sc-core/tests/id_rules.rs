//! SC-A9-9：长度、字符集、首字符溢出、Nil 与类型隔离。

use sc_core::error::{DomainError, InvalidIdKind};
use sc_core::id::{KpId, NodeId, SourceId};
use sc_core::ulid::Ulid;

fn expect_invalid(text: &str) -> InvalidIdKind {
    match Ulid::parse(text) {
        Err(DomainError::InvalidId { kind }) => kind,
        other => panic!("expected InvalidId, got {other:?}"),
    }
}

#[test]
fn length_reports_actual() {
    assert_eq!(expect_invalid(""), InvalidIdKind::Length { actual: 0 });
    assert_eq!(
        expect_invalid(&"0".repeat(25)),
        InvalidIdKind::Length { actual: 25 }
    );
    assert_eq!(
        expect_invalid(&"0".repeat(27)),
        InvalidIdKind::Length { actual: 27 }
    );
}

#[test]
fn charset_rejects_crockford_exclusions() {
    for (position, character) in [(1usize, 'I'), (2, 'L'), (3, 'O'), (4, 'U')] {
        let mut text = String::from("0");
        text.push_str(&"0".repeat(25));
        text.replace_range(position..=position, &character.to_string());
        assert_eq!(
            expect_invalid(&text),
            InvalidIdKind::Charset { position },
            "character {character}"
        );
    }
}

#[test]
fn charset_rejects_symbols_and_spaces() {
    let mut text = String::from("0");
    text.push_str(&"0".repeat(25));
    text.replace_range(5..=5, "!");
    assert_eq!(
        expect_invalid(&text),
        InvalidIdKind::Charset { position: 5 }
    );
    let mut spaced = String::from("0");
    spaced.push_str(&"0".repeat(25));
    spaced.replace_range(6..=6, " ");
    assert_eq!(
        expect_invalid(&spaced),
        InvalidIdKind::Charset { position: 6 }
    );
}

#[test]
fn first_char_overflow_boundary() {
    for character in ['8', '9', 'Z'] {
        let mut text = String::from(character);
        text.push_str(&"0".repeat(25));
        assert_eq!(
            expect_invalid(&text),
            InvalidIdKind::Overflow {
                first_char: character
            }
        );
    }
    for character in ['0', '7'] {
        let mut text = String::from(character);
        text.push_str(&"0".repeat(25));
        assert!(Ulid::parse(&text).is_ok(), "first char {character}");
    }
}

#[test]
fn nil_forbidden_for_kp() {
    assert_eq!(
        KpId::new(Ulid::NIL).expect_err("nil kp"),
        DomainError::NilIdForbidden { entity: "kp" }
    );
}

#[test]
fn nil_forbidden_for_node_and_source() {
    assert_eq!(
        NodeId::new(Ulid::NIL).expect_err("nil node"),
        DomainError::NilIdForbidden { entity: "node" }
    );
    assert_eq!(
        SourceId::new(Ulid::NIL).expect_err("nil source"),
        DomainError::NilIdForbidden { entity: "source" }
    );
}

#[test]
fn type_isolation_positive_construction() {
    let kp = KpId::from_parts(1, [0u8; 10]).expect("kp");
    let node = NodeId::from_parts(2, [0u8; 10]).expect("node");
    let source = SourceId::from_parts(3, [0u8; 10]).expect("source");
    assert_eq!(KpId::parse(&kp.to_text()).expect("kp parse"), kp);
    assert_eq!(NodeId::parse(&node.to_text()).expect("node parse"), node);
    assert_eq!(
        SourceId::parse(&source.to_text()).expect("source parse"),
        source
    );
    assert_eq!(kp.as_ulid().timestamp_ms(), 1);
    assert_eq!(node.as_ulid().timestamp_ms(), 2);
    assert_eq!(source.as_ulid().timestamp_ms(), 3);
}
