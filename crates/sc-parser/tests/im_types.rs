//! `im_types_`：公开类型的最小面与封闭码集合。

use std::collections::HashSet;

use sc_parser::api::{Block, Metadata};
use sc_parser::api_image::{
    AlphaMode, ExifOrientation, ImageDocument, ImageFailureCode, ImageMeta, ImageOptions,
    ImageOutcome, ImageStats, ImageWarningCode, NormalizedImage, OutputImageFormat, SourceFormat,
    VisionError, VisionPort, VisionText,
};

#[test]
fn im_types_options_defaults() {
    let options = ImageOptions::default();
    assert_eq!(options.max_input_bytes, 20 * 1024 * 1024);
    assert_eq!(options.max_pixels, 24_000_000);
    assert_eq!(options.max_long_edge, 1_600);
    assert_eq!(options.max_frames, 1_000);
    assert_eq!(options.max_output_chars, 2_000_000);
    assert_eq!(options.max_output_bytes, 8 * 1024 * 1024);
    assert_eq!(options.output_format, OutputImageFormat::Jpeg);
    assert_eq!(options.alpha_mode, AlphaMode::FlattenWhite);
    assert_eq!(options.exif_orientation, ExifOrientation::Apply);
    assert_eq!(options.max_warnings, 200);
}

#[test]
fn im_types_meta_and_pixel_count() {
    let meta = ImageMeta {
        file_name: Some("note.png"),
        source_url: Some("https://example.invalid/a.png"),
        declared_mime: Some("image/png"),
        locale_hint: Some("zh-Hans"),
    };
    assert_eq!(meta.file_name, Some("note.png"));
    let image = normalized();
    assert_eq!(image.pixel_count(), 1_600 * 1_599);
}

#[test]
fn im_types_failure_codes_unique_and_prefixed() {
    let codes = [
        ImageFailureCode::EmptyInput,
        ImageFailureCode::InvalidOption,
        ImageFailureCode::UnsupportedFormat,
        ImageFailureCode::DecodeFailed,
        ImageFailureCode::TooLargeBytes,
        ImageFailureCode::TooLargePixels,
        ImageFailureCode::PayloadTooLarge,
        ImageFailureCode::TooManyFrames,
        ImageFailureCode::VisionUnavailable,
        ImageFailureCode::VisionFailed,
        ImageFailureCode::VisionEmpty,
        ImageFailureCode::VisionTimeout,
        ImageFailureCode::VisionRejected,
        ImageFailureCode::TextTooLong,
        ImageFailureCode::TitleMissing,
    ];
    assert_eq!(codes.len(), 15);
    let unique: HashSet<&str> = codes.iter().map(|code| code.as_str()).collect();
    assert_eq!(unique.len(), 15);
    assert!(unique.iter().all(|code| code.starts_with("image.")));
}

#[test]
fn im_types_warning_codes_unique() {
    let codes = [
        ImageWarningCode::MimeMismatch,
        ImageWarningCode::TrailingBytes,
        ImageWarningCode::FileNameInvalid,
        ImageWarningCode::UrlInvalid,
        ImageWarningCode::ExifOrientationInvalid,
        ImageWarningCode::Animated,
        ImageWarningCode::ConfidenceAbsent,
        ImageWarningCode::VisionDetail,
        ImageWarningCode::WarningsTruncated,
    ];
    assert_eq!(codes.len(), 9);
    let unique: HashSet<&str> = codes.iter().map(|code| code.as_str()).collect();
    assert_eq!(unique.len(), 9);
}

#[test]
fn im_types_vision_port_object_safe_and_injectable() {
    struct Stub(&'static str);
    impl VisionPort for Stub {
        fn extract(
            &self,
            _image: &NormalizedImage,
            _meta: &ImageMeta<'_>,
        ) -> Result<VisionText, VisionError> {
            Ok(VisionText {
                text: self.0.to_owned(),
                title: None,
                language: None,
                confidence: Some(100),
                warnings: Vec::new(),
            })
        }
    }
    let ports: [Box<dyn VisionPort>; 2] = [Box::new(Stub("a")), Box::new(Stub("b"))];
    let image = normalized();
    let meta = ImageMeta::default();
    let first = ports[0].extract(&image, &meta).ok();
    let second = ports[1].extract(&image, &meta).ok();
    assert_eq!(first.map(|text| text.text), Some("a".to_owned()));
    assert_eq!(second.map(|text| text.text), Some("b".to_owned()));
}

#[test]
fn im_types_outcome_shapes() {
    let stats = ImageStats::default();
    let ok = ImageOutcome::Ok(ImageDocument {
        blocks: vec![Block::Paragraph {
            text: "ok".to_owned(),
        }],
        text: "ok".to_owned(),
        metadata: Metadata {
            title: "ok".to_owned(),
            byline: None,
            published_at: None,
            language: "und".to_owned(),
        },
        confidence: 100,
        warnings: Vec::new(),
        stats,
    });
    let failed = ImageOutcome::Err(sc_parser::api_image::ImageFailure {
        code: ImageFailureCode::EmptyInput,
        detail: None,
        stats: None,
    });
    assert!(matches!(ok, ImageOutcome::Ok(_)));
    assert!(matches!(failed, ImageOutcome::Err(_)));
}

fn normalized() -> NormalizedImage {
    NormalizedImage {
        bytes: vec![0u8; 4],
        format: OutputImageFormat::Jpeg,
        width: 1_600,
        height: 1_599,
        source_format: SourceFormat::Png,
        scale_numerator: 1_600,
        scale_denominator: 1_601,
        alpha_present: false,
        frame_count: 1,
        exif_orientation_applied: 1,
    }
}
