//! SC-A11：ULID 固定向量、往返、顺序一致、单调生成、回拨与进位。

use std::collections::HashSet;

use sc_core::error::{DomainError, InvalidIdKind};
use sc_core::ulid::{ULID_TEXT_LEN, ULID_TIMESTAMP_MAX, Ulid, UlidGenerator};

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

fn randomness_from(seed: u64) -> [u8; 10] {
    let mut state = seed;
    let mut bytes = [0u8; 10];
    for chunk in bytes.chunks_mut(8) {
        let value = splitmix64(&mut state).to_le_bytes();
        chunk.copy_from_slice(&value[..chunk.len()]);
    }
    bytes
}

fn vectors() -> Vec<(u64, [u8; 10])> {
    let timestamps = [
        1u64,
        1_731_000_000_000,
        ULID_TIMESTAMP_MAX,
        ULID_TIMESTAMP_MAX / 2,
    ];
    let mut values = Vec::new();
    for timestamp in timestamps {
        for seed in [1u64, 2, 3, 4] {
            values.push((timestamp, randomness_from(seed)));
        }
    }
    let mut state = 42u64;
    for _ in 0..16 {
        let timestamp = splitmix64(&mut state) % (ULID_TIMESTAMP_MAX + 1);
        let randomness = randomness_from(splitmix64(&mut state));
        values.push((timestamp, randomness));
    }
    values
}

#[test]
fn vectors_roundtrip_bit_exact() {
    let values = vectors();
    assert_eq!(values.len(), 32);
    for (timestamp, randomness) in values {
        let ulid = Ulid::from_parts(timestamp, randomness).expect("valid parts");
        assert_eq!(ulid.timestamp_ms(), timestamp);
        assert_eq!(Ulid::parse(&ulid.to_text()).expect("roundtrip"), ulid);
        assert_eq!(ulid.to_text().len(), ULID_TEXT_LEN);
    }
}

#[test]
fn mixed_case_parse_is_equivalent() {
    let ulid = Ulid::from_parts(1, randomness_from(7)).expect("valid");
    let text = ulid.to_text();
    let mixed: String = text
        .chars()
        .enumerate()
        .map(|(index, character)| {
            if index % 2 == 0 {
                character.to_ascii_lowercase()
            } else {
                character
            }
        })
        .collect();
    assert_eq!(Ulid::parse(&mixed).expect("mixed parse"), ulid);
}

#[test]
fn ord_matches_integer_and_text_order() {
    let mut state = 9u64;
    let mut values = Vec::new();
    for _ in 0..1_000 {
        let timestamp = splitmix64(&mut state) % (ULID_TIMESTAMP_MAX + 1);
        let randomness = randomness_from(splitmix64(&mut state));
        values.push(Ulid::from_parts(timestamp, randomness).expect("valid"));
    }
    let mut by_value = values.clone();
    by_value.sort();
    let texts: Vec<String> = by_value.iter().map(|ulid| ulid.to_text()).collect();
    let mut by_text = texts.clone();
    by_text.sort();
    assert_eq!(texts, by_text);
}

#[test]
fn eq_and_hash_are_consistent() {
    let first = Ulid::from_parts(5, randomness_from(3)).expect("valid");
    let second = Ulid::from_parts(5, randomness_from(3)).expect("valid");
    assert_eq!(first, second);
    let mut set = HashSet::new();
    set.insert(first);
    assert!(set.contains(&second));
}

#[test]
fn generator_is_strictly_monotonic() {
    let mut generator = UlidGenerator::new();
    let mut previous = generator
        .generate(1_731_000_000_000, randomness_from(1))
        .expect("first");
    for _ in 0..1_000 {
        let next = generator
            .generate(1_731_000_000_000, randomness_from(2))
            .expect("next");
        assert!(next > previous);
        previous = next;
    }
    assert_eq!(generator.last_timestamp_ms(), Some(1_731_000_000_000));
}

#[test]
fn generator_carries_when_randomness_exhausted() {
    let mut generator = UlidGenerator::new();
    let first = generator.generate(10, [0xFF; 10]).expect("first");
    let second = generator.generate(10, [0x00; 10]).expect("second");
    assert_eq!(second.timestamp_ms(), first.timestamp_ms() + 1);
    assert!(second > first);
}

#[test]
fn generator_rejects_clock_backwards() {
    let mut generator = UlidGenerator::new();
    generator
        .generate(1_000, randomness_from(1))
        .expect("first");
    let error = generator
        .generate(999, randomness_from(1))
        .expect_err("must reject");
    assert_eq!(
        error,
        DomainError::ClockWentBackwards {
            last_ms: 1_000,
            injected_ms: 999,
        }
    );
}

#[test]
fn nil_text_is_twenty_six_zeros() {
    assert!(Ulid::NIL.is_nil());
    assert_eq!(Ulid::NIL.to_text(), "0".repeat(ULID_TEXT_LEN));
    assert!(matches!(
        Ulid::from_parts(ULID_TIMESTAMP_MAX + 1, [0u8; 10]),
        Err(DomainError::InvalidId {
            kind: InvalidIdKind::TimestampOverflow { .. }
        })
    ));
}
