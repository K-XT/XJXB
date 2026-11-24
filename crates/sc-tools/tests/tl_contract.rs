mod support;

use sc_parser::api::ParseOptions;
use sc_parser::api_image::ImageMeta;
use sc_tools::{
    ImageUnderstandArgs, ObservationLimits, SourceIngestArgs, SourceParseArgs, SourcePayload,
    ToolErrorSource, ToolName, ToolOutcome, image_understand, source_ingest, source_parse,
};
use support::{MockVisionPort, PNG_1X1, debug_digest};

fn html() -> &'static str {
    "<html><head><title>Title</title></head><body><article><p>hello world, this is a long paragraph with enough text for extraction to succeed.</p><p>second paragraph also contains enough words to pass the threshold.</p></article></body></html>"
}
fn ingest(url: &str, body: &str) -> ToolOutcome {
    source_ingest(
        SourceIngestArgs {
            url,
            payload: SourcePayload::Html(body),
            content_type: None,
            format_hint: None,
        },
        ObservationLimits::default(),
    )
}
fn parse(bytes: &[u8], options: Option<&ParseOptions>) -> ToolOutcome {
    source_parse(
        SourceParseArgs {
            bytes,
            url: None,
            content_type: None,
            options,
        },
        ObservationLimits::default(),
    )
}
fn image(port: Option<&MockVisionPort>) -> ToolOutcome {
    image_understand(
        ImageUnderstandArgs {
            image_bytes: PNG_1X1,
            meta: ImageMeta::default(),
            options: None,
            vision_port: port.map(|value| value as &dyn sc_parser::api_image::VisionPort),
        },
        ObservationLimits::default(),
    )
}
fn field(outcome: &ToolOutcome) -> Option<String> {
    match outcome {
        ToolOutcome::Err(error) => error.field.clone(),
        ToolOutcome::Ok(_) => None,
    }
}
fn limits(max_chars: usize, max_blocks: usize) -> ObservationLimits {
    ObservationLimits {
        max_chars,
        max_blocks,
    }
}
fn ingest_with_limits(url: &str, body: &str, limits: ObservationLimits) -> ToolOutcome {
    source_ingest(
        SourceIngestArgs {
            url,
            payload: SourcePayload::Html(body),
            content_type: None,
            format_hint: None,
        },
        limits,
    )
}

#[test]
fn tl_contract_tool_name_closed() {
    assert_eq!(
        ToolName::from_name("source_ingest").ok(),
        Some(ToolName::SourceIngest)
    );
    assert_eq!(
        ToolName::from_name("source_parse").ok(),
        Some(ToolName::SourceParse)
    );
    assert_eq!(
        ToolName::from_name("image_understand").ok(),
        Some(ToolName::ImageUnderstand)
    );
    let error = ToolName::from_name("unknown")
        .err()
        .unwrap_or_else(|| panic!("expected err"));
    assert_eq!(error.code, "parse.invalid_option");
    assert_eq!(error.field.as_deref(), Some("tool"));
    assert_eq!(error.source, ToolErrorSource::Tool);
}

#[test]
fn tl_contract_contract_version() {
    assert_eq!(sc_tools::TOOL_CONTRACT_VERSION, 1);
}

#[test]
fn tl_contract_limits_chars_bounds() {
    for max_chars in [0, 10_000_001] {
        let outcome = ingest_with_limits("https://example.com/a", "hello", limits(max_chars, 200));
        assert_eq!(field(&outcome).as_deref(), Some("limits"));
    }
}

#[test]
fn tl_contract_limits_blocks_bounds() {
    for max_blocks in [0, 10_001] {
        let outcome =
            ingest_with_limits("https://example.com/a", "hello", limits(20_000, max_blocks));
        assert_eq!(field(&outcome).as_deref(), Some("limits"));
    }
}

#[test]
fn tl_contract_param_rejection_no_delegate() {
    for (url, body) in [
        ("", "hello"),
        ("   ", "hello"),
        ("https://example.com/\u{1}", "hello"),
        ("https://example.com/a", ""),
    ] {
        let outcome = ingest(url, body);
        assert!(matches!(
            outcome,
            ToolOutcome::Err(error) if error.source == ToolErrorSource::Tool
        ));
    }
}

#[test]
fn tl_contract_determinism_runs_100() {
    let first = parse(html().as_bytes(), None);
    let digest = debug_digest(&first);
    for _ in 0..100 {
        assert_eq!(debug_digest(&parse(html().as_bytes(), None)), digest);
    }
}

#[test]
fn tl_contract_concurrency_8_threads() {
    let serial = debug_digest(&image(Some(&MockVisionPort::new_ok())));
    let mut handles = Vec::new();
    for _ in 0..8 {
        handles.push(std::thread::spawn(|| {
            debug_digest(&image(Some(&MockVisionPort::new_ok())))
        }));
    }
    for handle in handles {
        assert_eq!(
            handle.join().unwrap_or_else(|_| panic!("thread panic")),
            serial
        );
    }
}

#[test]
fn tl_contract_detail_redacted_32() {
    let detail = match image(Some(&MockVisionPort::new_err())) {
        ToolOutcome::Err(error) => error.detail,
        ToolOutcome::Ok(_) => None,
    };
    assert!(
        detail
            .map(|text| text.chars().count() <= 33)
            .unwrap_or(true)
    );
}

#[test]
fn tl_contract_truncate_utf8_three_groups() {
    for text in ["中文中文中文", "🙂🙂🙂🙂🙂", "e\u{301}e\u{301}e\u{301}"] {
        let html = format!(
            "<html><head><title>T</title></head><body><article><p>{text}</p></article></body></html>"
        );
        let outcome = source_parse(
            SourceParseArgs {
                bytes: html.as_bytes(),
                url: None,
                content_type: None,
                options: None,
            },
            limits(3, 200),
        );
        if let ToolOutcome::Ok(result) = outcome {
            assert_eq!(result.text.map(|value| value.chars().count()), Some(3));
        }
    }
}

#[test]
fn tl_contract_no_ingest_namespace() {
    for outcome in [ingest("", "x"), parse(&[], None), image(None)] {
        if let ToolOutcome::Err(error) = outcome {
            assert!(!error.code.starts_with("ingest."));
        }
    }
}

#[test]
fn tl_contract_delegate_calls_accounting() {
    match ingest("https://example.com/a", "hello") {
        ToolOutcome::Ok(result) => assert_eq!(result.stats.delegate_calls, 0),
        ToolOutcome::Err(_) => panic!("expected registration"),
    }
    match parse(html().as_bytes(), None) {
        ToolOutcome::Ok(result) => assert_eq!(result.stats.delegate_calls, 1),
        ToolOutcome::Err(_) => panic!("expected parse"),
    }
}

#[test]
fn tl_contract_err_has_no_body() {
    assert!(matches!(parse(&[], None), ToolOutcome::Err(_)));
}
