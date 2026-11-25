#![allow(dead_code)]

pub mod kp;
pub mod tr;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use sc_parser::api_image::{
    ImageMeta, NormalizedImage, VisionError, VisionErrorKind, VisionPort, VisionText,
};
use sc_tools::ToolOutcome;

pub fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
}
pub fn read_fixture(relative: &str) -> Vec<u8> {
    std::fs::read(fixtures_root().join(relative)).unwrap_or_default()
}
pub const PNG_1X1: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];
pub const BMP_MAGIC: &[u8] = b"BM\x00\x00\x00\x00\x00\x00\x00\x00";
pub const WEBP_MAGIC: &[u8] = b"RIFF\x00\x00\x00\x00WEBP";
pub fn html_8mib() -> Vec<u8> {
    const SIZE: usize = 8 * 1024 * 1024;
    let footer = b"</body></html>";
    let mut bytes = Vec::with_capacity(SIZE);
    bytes.extend_from_slice(b"<html><head><title>T</title></head><body>");
    while bytes.len() + footer.len() + 8 <= SIZE {
        bytes.extend_from_slice(b"<p>x</p>");
    }
    while bytes.len() + footer.len() < SIZE {
        bytes.push(b' ');
    }
    bytes.extend_from_slice(footer);
    bytes
}
enum Mode {
    Ok,
    Err,
}
pub struct MockVisionPort {
    calls: AtomicUsize,
    mode: Mode,
}
impl MockVisionPort {
    pub fn new_ok() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            mode: Mode::Ok,
        }
    }
    pub fn new_err() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            mode: Mode::Err,
        }
    }
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl VisionPort for MockVisionPort {
    fn extract(
        &self,
        _image: &NormalizedImage,
        _meta: &ImageMeta<'_>,
    ) -> Result<VisionText, VisionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match self.mode {
            Mode::Ok => Ok(VisionText {
                text: "vision ok".to_owned(),
                title: Some("Shot".to_owned()),
                language: Some("und".to_owned()),
                confidence: Some(90),
                warnings: Vec::new(),
            }),
            Mode::Err => Err(VisionError {
                kind: VisionErrorKind::Failed,
                detail: Some("mock failed".to_owned()),
            }),
        }
    }
}
pub fn debug_digest(outcome: &ToolOutcome) -> String {
    format!("{outcome:?}")
}
