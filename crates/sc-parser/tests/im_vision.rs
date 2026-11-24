//! `im_vision_`：端口注入、4 类错误映射、文本校验与元数据兜底。

use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{DynamicImage, ImageFormat};
use sc_parser::api_image::{
    ImageFailureCode, ImageMeta, ImageOptions, ImageOutcome, ImageWarningCode, NormalizedImage,
    VisionError, VisionErrorKind, VisionPort, VisionText, extract,
};

enum Reply {
    Text(VisionText),
    Error(VisionErrorKind),
}

struct Stub {
    reply: Reply,
    calls: AtomicUsize,
}

impl Stub {
    fn new(reply: Reply) -> Self {
        Self {
            reply,
            calls: AtomicUsize::new(0),
        }
    }
}

impl VisionPort for Stub {
    fn extract(
        &self,
        _image: &NormalizedImage,
        _meta: &ImageMeta<'_>,
    ) -> Result<VisionText, VisionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match &self.reply {
            Reply::Text(text) => Ok(text.clone()),
            Reply::Error(kind) => Err(VisionError {
                kind: *kind,
                detail: None,
            }),
        }
    }
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    DynamicImage::new_rgb8(2, 2)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .unwrap_or_else(|error| panic!("{error}"));
    bytes
}

fn text(value: &str) -> VisionText {
    VisionText {
        text: value.to_owned(),
        title: Some("Caption".to_owned()),
        language: Some("zh-Hans".to_owned()),
        confidence: Some(100),
        warnings: Vec::new(),
    }
}

fn run(reply: Reply, meta: ImageMeta<'_>, options: &ImageOptions) -> (ImageOutcome, usize) {
    let stub = std::sync::Arc::new(Stub::new(reply));
    let outcome = extract(&png(), &meta, options, Some(stub.as_ref()));
    let calls = stub.calls.load(Ordering::SeqCst);
    (outcome, calls)
}

fn code(outcome: &ImageOutcome) -> Option<ImageFailureCode> {
    match outcome {
        ImageOutcome::Err(failure) => Some(failure.code),
        ImageOutcome::Ok(_) => None,
    }
}

#[test]
fn im_vision_missing_port_fails() {
    let outcome = extract(
        &png(),
        &ImageMeta::default(),
        &ImageOptions::default(),
        None,
    );
    let failure = match outcome {
        ImageOutcome::Err(failure) => failure,
        ImageOutcome::Ok(_) => panic!("expected failure"),
    };
    assert_eq!(failure.code, ImageFailureCode::VisionUnavailable);
    let stats = failure.stats.unwrap_or_default();
    assert!(stats.preprocess_done);
}

#[test]
fn im_vision_error_kinds_map_one_to_one() {
    for (kind, expected) in [
        (
            VisionErrorKind::Unavailable,
            ImageFailureCode::VisionUnavailable,
        ),
        (VisionErrorKind::Rejected, ImageFailureCode::VisionRejected),
        (VisionErrorKind::Timeout, ImageFailureCode::VisionTimeout),
        (VisionErrorKind::Failed, ImageFailureCode::VisionFailed),
    ] {
        let (outcome, _) = run(
            Reply::Error(kind),
            ImageMeta::default(),
            &ImageOptions::default(),
        );
        assert_eq!(code(&outcome), Some(expected));
    }
}

#[test]
fn im_vision_calls_once() {
    let (outcome, calls) = run(
        Reply::Text(text("hello")),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    assert_eq!(calls, 1);
    assert!(matches!(outcome, ImageOutcome::Ok(_)));
}

#[test]
fn im_vision_empty_and_too_long() {
    let (empty, _) = run(
        Reply::Text(text(" \r\n\0\t ")),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    assert_eq!(code(&empty), Some(ImageFailureCode::VisionEmpty));

    let options = ImageOptions {
        max_output_chars: 4,
        ..ImageOptions::default()
    };
    let (too_long, _) = run(Reply::Text(text("abcde")), ImageMeta::default(), &options);
    assert_eq!(code(&too_long), Some(ImageFailureCode::TextTooLong));
    let (exact, _) = run(Reply::Text(text("abcd")), ImageMeta::default(), &options);
    assert!(matches!(exact, ImageOutcome::Ok(_)));
}

#[test]
fn im_vision_confidence_bounds() {
    let mut absent = text("hello");
    absent.confidence = None;
    let (outcome, _) = run(
        Reply::Text(absent),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    let document = match outcome {
        ImageOutcome::Ok(document) => document,
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(document.confidence, 100);
    assert!(
        document
            .warnings
            .iter()
            .any(|warning| warning.code == ImageWarningCode::ConfidenceAbsent)
    );

    let mut over = text("hello");
    over.confidence = Some(101);
    let (failed, _) = run(
        Reply::Text(over),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    assert_eq!(code(&failed), Some(ImageFailureCode::VisionFailed));
}

#[test]
fn im_vision_title_fallback_chain() {
    let mut with_title = text("hello");
    with_title.title = Some("  Caption  ".to_owned());
    let (named, _) = run(
        Reply::Text(with_title),
        ImageMeta {
            file_name: Some("note.png"),
            ..ImageMeta::default()
        },
        &ImageOptions::default(),
    );
    match named {
        ImageOutcome::Ok(document) => assert_eq!(document.metadata.title, "Caption"),
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    }

    let mut untitled = text("hello");
    untitled.title = None;
    let (from_file, _) = run(
        Reply::Text(untitled.clone()),
        ImageMeta {
            file_name: Some("note.png"),
            ..ImageMeta::default()
        },
        &ImageOptions::default(),
    );
    match from_file {
        ImageOutcome::Ok(document) => assert_eq!(document.metadata.title, "note"),
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    }

    let (missing, _) = run(
        Reply::Text(untitled),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    assert_eq!(code(&missing), Some(ImageFailureCode::TitleMissing));
}

#[test]
fn im_vision_clean_and_language() {
    let mut plain = text("  a\r\nb\rc\0  ");
    plain.language = Some("  ".to_owned());
    let (outcome, _) = run(
        Reply::Text(plain),
        ImageMeta::default(),
        &ImageOptions::default(),
    );
    let document = match outcome {
        ImageOutcome::Ok(document) => document,
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(document.text, "a\nb\nc");
    assert_eq!(document.metadata.language, "und");
}
