mod support;

use sc_parser::api_image::{ImageMeta, ImageOptions};
use sc_tools::{
    ImageUnderstandArgs, ObservationLimits, ToolErrorSource, ToolOutcome, image_understand,
};
use support::{BMP_MAGIC, MockVisionPort, PNG_1X1};

fn run(
    bytes: &[u8],
    meta: ImageMeta<'_>,
    options: Option<&ImageOptions>,
    port: Option<&MockVisionPort>,
) -> ToolOutcome {
    let vision = port.map(|value| value as &dyn sc_parser::api_image::VisionPort);
    image_understand(
        ImageUnderstandArgs {
            image_bytes: bytes,
            meta,
            options,
            vision_port: vision,
        },
        ObservationLimits::default(),
    )
}

fn field_of(outcome: &ToolOutcome) -> Option<String> {
    match outcome {
        ToolOutcome::Err(error) => error.field.clone(),
        ToolOutcome::Ok(_) => None,
    }
}

#[test]
fn tl_image_invalid_shapes_five() {
    for prefix in [
        &b"data:"[..],
        &b"base64:"[..],
        &b"http://"[..],
        &b"https://"[..],
        &b"file://"[..],
    ] {
        let outcome = run(prefix, ImageMeta::default(), None, None);
        assert_eq!(field_of(&outcome).as_deref(), Some("image_bytes"));
        assert!(matches!(
            outcome,
            ToolOutcome::Err(error) if error.source == ToolErrorSource::Tool
        ));
    }
}

#[test]
fn tl_image_port_none_unavailable() {
    let outcome = run(PNG_1X1, ImageMeta::default(), None, None);
    assert!(matches!(
        outcome,
        ToolOutcome::Err(error)
            if error.code == "image.vision_unavailable" && error.source == ToolErrorSource::Image
    ));
}

#[test]
fn tl_image_failure_codes_sampled() {
    let cases = [
        (&[][..], None, "image.empty_input"),
        (BMP_MAGIC, None, "image.unsupported_format"),
        (&PNG_1X1[..20], None, "image.decode_failed"),
    ];
    for (bytes, options, code) in cases {
        let outcome = run(bytes, ImageMeta::default(), options, None);
        assert!(matches!(
            outcome,
            ToolOutcome::Err(error) if error.code == code && error.source == ToolErrorSource::Image
        ));
    }
    let options = ImageOptions {
        max_input_bytes: 16,
        ..ImageOptions::default()
    };
    let outcome = run(&[0u8; 17], ImageMeta::default(), Some(&options), None);
    assert!(matches!(
        outcome,
        ToolOutcome::Err(error) if error.code == "image.too_large_bytes"
    ));
}

#[test]
fn tl_image_mock_port_mapping() {
    let port = MockVisionPort::new_ok();
    let outcome = run(PNG_1X1, ImageMeta::default(), None, Some(&port));
    match outcome {
        ToolOutcome::Ok(result) => {
            assert_eq!(result.stats.delegate_calls, 1);
            assert_eq!(result.stats.vision_used, Some(true));
            assert_eq!(result.stats.preprocess_done, Some(true));
            assert_eq!(result.confidence, Some(90));
            assert_eq!(result.text.as_deref(), Some("vision ok"));
            assert_eq!(
                result.metadata.as_ref().map(|value| value.title.as_str()),
                Some("Shot")
            );
            assert_eq!(port.calls(), 1);
        }
        ToolOutcome::Err(_) => panic!("expected success"),
    }
}

#[test]
fn tl_image_options_not_clamped() {
    let options = ImageOptions {
        max_input_bytes: 16,
        ..ImageOptions::default()
    };
    let outcome = run(&[0u8; 17], ImageMeta::default(), Some(&options), None);
    assert!(matches!(
        outcome,
        ToolOutcome::Err(error) if error.code == "image.too_large_bytes"
    ));
}

#[test]
fn tl_image_meta_field_validation() {
    let long_url = "a".repeat(2_049);
    let long_mime = "a".repeat(129);
    let long_locale = "a".repeat(65);
    let cases = [
        (
            ImageMeta {
                file_name: Some("a\\b"),
                ..ImageMeta::default()
            },
            "file_name",
        ),
        (
            ImageMeta {
                source_url: Some(&long_url),
                ..ImageMeta::default()
            },
            "source_url",
        ),
        (
            ImageMeta {
                declared_mime: Some(&long_mime),
                ..ImageMeta::default()
            },
            "declared_mime",
        ),
        (
            ImageMeta {
                locale_hint: Some(&long_locale),
                ..ImageMeta::default()
            },
            "locale_hint",
        ),
    ];
    for (meta, field) in cases {
        let outcome = run(PNG_1X1, meta, None, None);
        assert_eq!(field_of(&outcome).as_deref(), Some(field));
    }
}
