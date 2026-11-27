#![allow(dead_code)]
//! 职责：熵源、一次性 token 的格式、常量时间比较与原子消费。

use std::fmt;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TokenGenFailed;

#[derive(Clone, PartialEq, Eq)]
pub struct SecretToken {
    value: String,
}

impl SecretToken {
    pub(crate) fn generate() -> Result<Self, TokenGenFailed> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| TokenGenFailed)?;
        Ok(Self {
            value: encode_base64url(&bytes),
        })
    }

    #[cfg(test)]
    pub(crate) fn from_value(value: &str) -> Self {
        Self {
            value: value.to_owned(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SecretToken(<redacted; len={}>)", self.value.len())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    Accepted,
    Invalid,
}

pub(crate) struct TokenSlot {
    inner: Mutex<Option<SecretToken>>,
}

impl TokenSlot {
    pub(crate) fn new(token: SecretToken) -> Self {
        Self {
            inner: Mutex::new(Some(token)),
        }
    }

    pub(crate) fn verify_and_consume(&self, candidate: &str) -> Verdict {
        let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let Some(token) = guard.as_ref() else {
            return Verdict::Invalid;
        };
        if ct_eq(token.as_str().as_bytes(), candidate.as_bytes()) {
            *guard = None;
            Verdict::Accepted
        } else {
            Verdict::Invalid
        }
    }
}

fn ct_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    std::hint::black_box(diff) == 0
}

fn encode_base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(chunk.get(1).copied().unwrap_or(0));
        let b2 = u32::from(chunk.get(2).copied().unwrap_or(0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        for shift in [18, 12, 6, 0] {
            if (shift == 6 && chunk.len() < 2) || (shift == 0 && chunk.len() < 3) {
                break;
            }
            out.push(char::from(ALPHABET[((triple >> shift) & 0x3f) as usize]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::io::Write;
    use std::sync::{Arc, Barrier};

    use super::*;

    fn token() -> SecretToken {
        SecretToken::generate().unwrap_or_else(|_| panic!("token generation failed"))
    }

    #[test]
    fn si_token_gen_shape() {
        let valid = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        for _ in 0..1_000 {
            let token = token();
            assert_eq!(token.as_str().len(), 43);
            assert!(token.as_str().bytes().all(valid));
        }
    }

    #[test]
    fn si_token_gen_unique_local() {
        let tokens: HashSet<String> = (0..20).map(|_| token().as_str().to_owned()).collect();
        assert_eq!(tokens.len(), 20);
    }

    #[test]
    fn si_token_slot_atomic() {
        let slot = Arc::new(TokenSlot::new(SecretToken::from_value("candidate-43")));
        let barrier = Arc::new(Barrier::new(2));
        let mut handles = Vec::new();
        for _ in 0..2 {
            let (slot, barrier) = (Arc::clone(&slot), Arc::clone(&barrier));
            handles.push(std::thread::spawn(move || {
                barrier.wait();
                slot.verify_and_consume("candidate-43")
            }));
        }
        let verdicts: Vec<Verdict> = handles
            .into_iter()
            .map(|handle| handle.join().unwrap_or_else(|_| panic!("thread panicked")))
            .collect();
        assert_eq!(
            verdicts.iter().filter(|v| **v == Verdict::Accepted).count(),
            1
        );
        assert_eq!(slot.verify_and_consume("candidate-43"), Verdict::Invalid);
    }

    #[test]
    fn si_token_use_constant_time() {
        let base = "A".repeat(43);
        let mut head = "B".to_owned();
        head.push_str(&base[1..]);
        let mut tail = base[..42].to_owned();
        tail.push('B');
        let mut samples: [Vec<u128>; 2] = std::array::from_fn(|_| Vec::with_capacity(10_000));
        for _ in 0..10_000 {
            for (index, probe) in [&head, &tail].into_iter().enumerate() {
                let start = std::time::Instant::now();
                let _ = ct_eq(base.as_bytes(), probe.as_bytes());
                samples[index].push(start.elapsed().as_nanos());
            }
        }
        let medians = samples.map(|mut sample| {
            sample.sort_unstable();
            sample[sample.len() / 2]
        });
        let _ = writeln!(
            std::io::stderr(),
            "ct_eq median head={}ns tail={}ns",
            medians[0],
            medians[1]
        );
        let ratio = medians[0].max(medians[1]) as f64 / medians[0].min(medians[1]).max(1) as f64;
        assert!(ratio <= 1.2, "constant-time median ratio={ratio:.2}");
    }

    #[test]
    fn si_secret_debug_redacted() {
        let token = SecretToken::from_value("plain-secret-value");
        let debug = format!("{token:?}");
        assert!(debug.contains("<redacted"));
        assert!(!debug.contains(token.as_str()));
    }

    #[test]
    fn si_token_gen_entropy_source() {
        let source = include_str!("token.rs");
        let device_path = ["/", "dev", "/"].concat();
        let cross_platform_api = ["getrandom", "::", "fill"].concat();
        assert_eq!(source.matches(device_path.as_str()).count(), 0);
        assert_eq!(source.matches(cross_platform_api.as_str()).count(), 1);
    }
}
