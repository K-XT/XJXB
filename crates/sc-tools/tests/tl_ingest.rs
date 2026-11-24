mod support;

use sc_tools::{ObservationLimits, SourceIngestArgs, SourcePayload, ToolOutcome, source_ingest};

fn run(url: &str, payload: SourcePayload<'_>) -> ToolOutcome {
    source_ingest(
        SourceIngestArgs {
            url,
            payload,
            content_type: None,
            format_hint: None,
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
fn tl_ingest_url_missing_or_blank() {
    for url in ["", "   "] {
        let outcome = run(url, SourcePayload::Html("hello"));
        assert_eq!(field_of(&outcome).as_deref(), Some("url"));
    }
}

#[test]
fn tl_ingest_url_control_chars() {
    let outcome = run("https://example.com/\u{7}", SourcePayload::Html("hello"));
    assert_eq!(field_of(&outcome).as_deref(), Some("url"));
}

#[test]
fn tl_ingest_url_too_long() {
    let url = "a".repeat(2_049);
    let outcome = run(&url, SourcePayload::Html("hello"));
    assert_eq!(field_of(&outcome).as_deref(), Some("url"));
    match outcome {
        ToolOutcome::Err(error) => assert_eq!(error.limit, Some(2_048)),
        ToolOutcome::Ok(_) => panic!("expected error"),
    }
}

#[test]
fn tl_ingest_payload_blank() {
    assert_eq!(
        field_of(&run("https://example.com/a", SourcePayload::Html(""))).as_deref(),
        Some("payload")
    );
    assert_eq!(
        field_of(&run("https://example.com/a", SourcePayload::Bytes(&[]))).as_deref(),
        Some("payload")
    );
}

#[test]
fn tl_ingest_payload_limit_boundary() {
    let exact = vec![b'x'; 5_242_880];
    let outcome = run("https://example.com/a", SourcePayload::Bytes(&exact));
    assert!(matches!(outcome, ToolOutcome::Ok(_)));
    let over = vec![b'x'; 5_242_881];
    let outcome = run("https://example.com/a", SourcePayload::Bytes(&over));
    assert_eq!(field_of(&outcome).as_deref(), Some("payload"));
    match outcome {
        ToolOutcome::Err(error) => assert_eq!(error.limit, Some(5_242_880)),
        ToolOutcome::Ok(_) => panic!("expected error"),
    }
}

#[test]
fn tl_ingest_registration_fields_closed() {
    let outcome = run("https://example.com/a", SourcePayload::Html("hello"));
    match outcome {
        ToolOutcome::Ok(result) => {
            assert_eq!(result.stats.delegate_calls, 0);
            assert!(result.blocks.is_none());
            assert!(result.text.is_none());
            assert!(result.metadata.is_none());
            assert!(result.source_registration.is_some());
            let registration = result
                .source_registration
                .unwrap_or_else(|| panic!("missing"));
            assert_eq!(registration.payload_bytes, 5);
            assert_eq!(registration.parseable, None);
            assert_eq!(registration.result_code, "registered");
            assert_eq!(registration.warning_count, 0);
        }
        ToolOutcome::Err(_) => panic!("expected registration"),
    }
}

#[test]
fn tl_ingest_repeat_no_dedup() {
    let first = run("https://example.com/a", SourcePayload::Html("hello"));
    let second = run("https://example.com/a", SourcePayload::Html("hello"));
    for outcome in [first, second] {
        assert!(matches!(outcome, ToolOutcome::Ok(_)));
    }
}
