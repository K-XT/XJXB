//! `im_pipeline_`：编排链路与 `ParseDocument` 投影。

#[path = "support/imagefix.rs"]
mod imagefix;

#[path = "support/sha256.rs"]
mod sha256;

use sc_parser::api::{Block, WarningCode};
use sc_parser::api_documents::OutputFormat;
use sc_parser::api_image::{
    AlphaMode, ExifOrientation, ImageFailureCode, ImageMeta, ImageOptions, ImageOutcome,
    ImageWarningCode, NormalizedImage, OutputImageFormat, SourceFormat, VisionError, VisionPort,
    VisionText, extract, preprocess,
};

struct Stub {
    text: &'static str,
    title: Option<&'static str>,
    language: Option<&'static str>,
    confidence: Option<u8>,
}

impl VisionPort for Stub {
    fn extract(
        &self,
        _image: &NormalizedImage,
        _meta: &ImageMeta<'_>,
    ) -> Result<VisionText, VisionError> {
        Ok(VisionText {
            text: self.text.to_owned(),
            title: self.title.map(str::to_owned),
            language: self.language.map(str::to_owned),
            confidence: self.confidence,
            warnings: Vec::new(),
        })
    }
}

fn stub() -> Stub {
    Stub {
        text: "line1\nline2\n\nline3",
        title: Some("Caption"),
        language: Some("zh-Hans"),
        confidence: Some(90),
    }
}

#[test]
fn im_pipeline_png_extract_ok() {
    let bytes = imagefix::png(4, 2, false);
    let outcome = extract(
        &bytes,
        &ImageMeta::default(),
        &ImageOptions::default(),
        Some(&stub()),
    );
    let document = match outcome {
        ImageOutcome::Ok(document) => document,
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(document.blocks.len(), 2);
    assert_eq!(document.text, "line1\nline2\nline3");
    assert!(matches!(&document.blocks[0], Block::Paragraph { text } if text == "line1\nline2"));
    assert_eq!(document.metadata.title, "Caption");
    assert_eq!(document.metadata.byline, None);
    assert_eq!(document.metadata.published_at, None);
    assert_eq!(document.metadata.language, "zh-Hans");
    assert_eq!(document.confidence, 90);
    assert_eq!(document.stats.out_width, 4);
    assert_eq!(document.stats.out_height, 2);
    assert_eq!(document.stats.frame_count, 1);
    assert!(!document.stats.animated);
    assert!(document.stats.vision_used);
    assert!(document.stats.preprocess_done);
    assert_eq!(document.stats.block_count, 2);
    assert_eq!(document.stats.text_chars, document.text.chars().count());
}

#[test]
fn im_pipeline_preprocess_without_port() {
    let bytes = imagefix::png(4, 2, false);
    let normalized = match preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default()) {
        Ok(normalized) => normalized,
        Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!((normalized.width, normalized.height), (4, 2));
    assert_eq!(
        normalized.source_format,
        sc_parser::api_image::SourceFormat::Png
    );
    assert_eq!(normalized.frame_count, 1);
    assert_eq!(normalized.exif_orientation_applied, 0);
    assert!(normalized.bytes.starts_with(b"\xFF\xD8"));
}

#[test]
fn im_pipeline_vision_unavailable_keeps_stats() {
    let bytes = imagefix::png(4, 2, false);
    let outcome = extract(
        &bytes,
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
    assert!(!stats.decode_aborted);
    assert_eq!(stats.input_bytes, bytes.len());
}

#[test]
fn im_pipeline_empty_and_invalid_options() {
    let empty = extract(&[], &ImageMeta::default(), &ImageOptions::default(), None);
    assert!(matches!(
        empty,
        ImageOutcome::Err(failure) if failure.code == ImageFailureCode::EmptyInput
    ));

    let options = ImageOptions {
        max_long_edge: 1,
        ..ImageOptions::default()
    };
    let invalid = extract(
        &imagefix::png(2, 2, false),
        &ImageMeta::default(),
        &options,
        None,
    );
    assert!(matches!(
        invalid,
        ImageOutcome::Err(failure)
            if failure.code == ImageFailureCode::InvalidOption
                && failure.detail.as_deref() == Some("max_long_edge")
    ));
}

#[test]
fn im_pipeline_title_missing() {
    struct NoTitle;
    impl VisionPort for NoTitle {
        fn extract(
            &self,
            _image: &NormalizedImage,
            _meta: &ImageMeta<'_>,
        ) -> Result<VisionText, VisionError> {
            Ok(VisionText {
                text: "hello".to_owned(),
                title: None,
                language: None,
                confidence: Some(100),
                warnings: Vec::new(),
            })
        }
    }
    let outcome = extract(
        &imagefix::png(2, 2, false),
        &ImageMeta::default(),
        &ImageOptions::default(),
        Some(&NoTitle),
    );
    assert!(matches!(
        outcome,
        ImageOutcome::Err(failure) if failure.code == ImageFailureCode::TitleMissing
    ));
}

#[test]
fn im_pipeline_alpha_preserve_forces_png() {
    let bytes = imagefix::png(2, 2, true);
    let options = ImageOptions {
        alpha_mode: AlphaMode::Preserve,
        output_format: OutputImageFormat::Png,
        ..ImageOptions::default()
    };
    let normalized = match preprocess(&bytes, &ImageMeta::default(), &options) {
        Ok(normalized) => normalized,
        Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(normalized.format, OutputImageFormat::Png);
    assert!(normalized.alpha_present);
    assert!(normalized.bytes.starts_with(b"\x89PNG"));
}

#[test]
fn im_pipeline_into_parse_document_projection() {
    let bytes = imagefix::png(4, 2, false);
    let outcome = extract(
        &bytes,
        &ImageMeta {
            declared_mime: Some("image/jpeg"),
            ..ImageMeta::default()
        },
        &ImageOptions::default(),
        Some(&stub()),
    );
    let document = match outcome {
        ImageOutcome::Ok(document) => document,
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    };
    assert!(
        document
            .warnings
            .iter()
            .any(|warning| warning.code == ImageWarningCode::MimeMismatch)
    );
    let blocks = document.blocks.len();
    let text = document.text.clone();
    let title = document.metadata.title.clone();
    let confidence = document.confidence;
    let parsed = document.into_parse_document();
    assert_eq!(parsed.blocks.len(), blocks);
    assert_eq!(parsed.text, text);
    assert_eq!(parsed.metadata.title, title);
    assert_eq!(parsed.confidence, confidence);
    assert_eq!(parsed.stats.format, OutputFormat::Image);
    assert_eq!(parsed.stats.block_count, blocks);
    assert_eq!(parsed.stats.char_count, parsed.text.chars().count());
    assert!(
        parsed
            .warnings
            .iter()
            .all(|warning| warning.code == WarningCode::Other)
    );
    assert!(
        parsed
            .warnings
            .iter()
            .any(|warning| warning.detail.as_deref() == Some("img:mime_mismatch"))
    );
}
#[test]
fn im_format_four_positive() {
    let png = preprocess(
        &imagefix::png(4, 2, false),
        &ImageMeta::default(),
        &ImageOptions::default(),
    )
    .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!(png.source_format, SourceFormat::Png);

    let jpeg = preprocess(
        &imagefix::jpeg(4, 2),
        &ImageMeta::default(),
        &ImageOptions::default(),
    )
    .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!(jpeg.source_format, SourceFormat::Jpeg);

    let gif = preprocess(
        &imagefix::gif_animated(),
        &ImageMeta::default(),
        &ImageOptions::default(),
    )
    .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!(gif.source_format, SourceFormat::Gif);

    let webp_bytes = imagefix::webp(4, 2).unwrap_or_else(|| panic!("webp encoder unavailable"));
    let webp = preprocess(&webp_bytes, &ImageMeta::default(), &ImageOptions::default())
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!(webp.source_format, SourceFormat::Webp);
}

#[test]
fn im_alpha_flatten_white() {
    let bytes = imagefix::png(4, 4, true);
    let normalized = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default())
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    let decoded = image::load_from_memory(&normalized.bytes)
        .unwrap_or_else(|error| panic!("{error}"))
        .to_rgb8();
    let pixel = decoded.get_pixel(0, 0);
    assert!(pixel[0] >= 250 && pixel[1] >= 250 && pixel[2] >= 250);
}

#[test]
fn im_alpha_preserve_keeps_alpha() {
    let bytes = imagefix::png(4, 4, true);
    let options = ImageOptions {
        alpha_mode: AlphaMode::Preserve,
        output_format: OutputImageFormat::Png,
        ..ImageOptions::default()
    };
    let normalized = preprocess(&bytes, &ImageMeta::default(), &options)
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert!(normalized.alpha_present);
    let decoded = image::load_from_memory(&normalized.bytes)
        .unwrap_or_else(|error| panic!("{error}"))
        .to_rgba8();
    assert_eq!(decoded.get_pixel(0, 0)[3], 0);
}

#[test]
fn im_anim_first_frame_only() {
    let bytes = imagefix::gif_animated();
    let normalized = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default())
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!(normalized.frame_count, 2);
    assert_eq!((normalized.width, normalized.height), (2, 2));
}

#[test]
fn im_exif_ignore_matches_normal() {
    let bytes = imagefix::jpeg_with_orientation(6);
    let applied = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default())
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!((applied.width, applied.height), (1, 2));
    assert_eq!(applied.exif_orientation_applied, 6);

    let options = ImageOptions {
        exif_orientation: ExifOrientation::Ignore,
        ..ImageOptions::default()
    };
    let ignored = preprocess(&bytes, &ImageMeta::default(), &options)
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    assert_eq!((ignored.width, ignored.height), (2, 1));
    assert_eq!(ignored.exif_orientation_applied, 0);
}

#[test]
fn im_link_blocks_title_confidence() {
    let stub = Stub {
        text: "a\nb\n\nc",
        title: None,
        language: None,
        confidence: None,
    };
    let outcome = extract(
        &imagefix::png(4, 2, false),
        &ImageMeta {
            file_name: Some("note.png"),
            ..ImageMeta::default()
        },
        &ImageOptions::default(),
        Some(&stub),
    );
    let document = match outcome {
        ImageOutcome::Ok(document) => document,
        ImageOutcome::Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(document.blocks.len(), 2);
    assert_eq!(document.text, "a\nb\nc");
    assert_eq!(document.metadata.title, "note");
    assert_eq!(document.confidence, 100);
    assert!(
        document
            .warnings
            .iter()
            .any(|warning| warning.code == ImageWarningCode::ConfidenceAbsent)
    );
    let parsed = document.into_parse_document();
    assert_eq!(parsed.stats.format, OutputFormat::Image);
    assert_eq!(parsed.stats.block_count, 2);
}

#[test]
fn im_determinism_runs_100() {
    assert_eq!(
        sha256::hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let bytes = imagefix::png(8, 4, false);
    let first = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default())
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    let expected = sha256::hex(&first.bytes);
    for _ in 0..100 {
        let next = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default())
            .unwrap_or_else(|failure| panic!("{:?}", failure.code));
        assert_eq!(next.bytes, first.bytes);
        assert_eq!((next.width, next.height), (first.width, first.height));
        assert_eq!(sha256::hex(&next.bytes), expected);
    }
    println!("determinism_sha256={expected}");
}
