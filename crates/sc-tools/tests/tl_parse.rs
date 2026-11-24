mod support;

use sc_parser::api::ParseOptions;
use sc_tools::{ObservationLimits, SourceParseArgs, ToolErrorSource, ToolOutcome, source_parse};
use support::{debug_digest, read_fixture};

fn parse(
    bytes: &[u8],
    url: Option<&str>,
    options: Option<&ParseOptions>,
    limits: ObservationLimits,
) -> ToolOutcome {
    source_parse(
        SourceParseArgs {
            bytes,
            url,
            content_type: None,
            options,
        },
        limits,
    )
}

#[test]
fn tl_parse_four_formats_single_entry() {
    let pdf_options = ParseOptions {
        format_hint: Some("paper_two_column.pdf".to_owned()),
        ..ParseOptions::default()
    };
    let md_options = ParseOptions {
        format_hint: Some("notes.md".to_owned()),
        ..ParseOptions::default()
    };
    let cases = [
        ("web/tech_blog.html", None, None),
        (
            "docs/rt03/paper_two_column.pdf",
            Some("https://example.com/paper_two_column"),
            Some(pdf_options),
        ),
        ("docs/rt03/course_notes.docx", None, None),
        ("docs/rt03/notes.md", None, Some(md_options)),
    ];
    for (relative, url, options) in cases {
        let bytes = read_fixture(relative);
        let outcome = parse(&bytes, url, options.as_ref(), ObservationLimits::default());
        match outcome {
            ToolOutcome::Ok(result) => assert_eq!(result.stats.delegate_calls, 1),
            ToolOutcome::Err(error) => panic!("{relative}: {}", error.code),
        }
    }
}

#[test]
fn tl_parse_failure_codes_passthrough() {
    let two = [b'a'; 2];
    let one = [b'a'; 1];
    let cases = [
        (&[][..], None),
        (b"not html".as_slice(), None),
        (
            &two[..],
            Some(ParseOptions {
                max_input_bytes: 1,
                ..ParseOptions::default()
            }),
        ),
        (
            &one[..],
            Some(ParseOptions {
                max_input_bytes: 0,
                ..ParseOptions::default()
            }),
        ),
    ];
    for (bytes, options) in cases {
        let outcome = parse(bytes, None, options.as_ref(), ObservationLimits::default());
        assert!(matches!(
            outcome,
            ToolOutcome::Err(error) if error.source == ToolErrorSource::Parse
        ));
    }
}

#[test]
fn tl_parse_options_default_equivalence() {
    let bytes = read_fixture("web/tech_blog.html");
    let none = parse(&bytes, None, None, ObservationLimits::default());
    let default = parse(
        &bytes,
        None,
        Some(&ParseOptions::default()),
        ObservationLimits::default(),
    );
    assert_eq!(debug_digest(&none), debug_digest(&default));
}

#[test]
fn tl_parse_options_explicit_passthrough() {
    let bytes = read_fixture("web/tech_blog.html");
    let small = ParseOptions {
        max_output_chars: 100,
        ..ParseOptions::default()
    };
    let outcome = parse(&bytes, None, Some(&small), ObservationLimits::default());
    assert!(matches!(
        outcome,
        ToolOutcome::Err(error)
            if error.code == "parse.too_large" && error.source == ToolErrorSource::Parse
    ));
}

#[test]
fn tl_parse_document_mapping_fields() {
    let bytes = read_fixture("web/tech_blog.html");
    let outcome = parse(&bytes, None, None, ObservationLimits::default());
    match outcome {
        ToolOutcome::Ok(result) => {
            assert!(result.blocks.is_some());
            assert!(result.text.is_some());
            assert!(result.metadata.is_some());
            assert!(result.confidence.is_some());
            assert!(result.stats.format.is_some());
            assert!(result.source_registration.is_none());
        }
        ToolOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tl_parse_text_blocks_truncation() {
    let bytes = read_fixture("web/wechat_long.html");
    let limits = ObservationLimits {
        max_chars: 100,
        max_blocks: 1,
    };
    let outcome = parse(&bytes, None, None, limits);
    match outcome {
        ToolOutcome::Ok(result) => {
            assert!(result.stats.text_truncated);
            assert!(result.stats.blocks_truncated);
            assert_eq!(result.stats.chars_out, 100);
            assert_eq!(result.stats.blocks_out, 1);
            assert!(result.truncated);
        }
        ToolOutcome::Err(error) => panic!("{}", error.code),
    }
}
