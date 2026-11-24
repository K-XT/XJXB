mod support;

use std::time::Instant;

use sc_tools::{
    ImageUnderstandArgs, ObservationLimits, SourceParseArgs, ToolOutcome, image_understand,
    source_parse,
};
use support::{MockVisionPort, PNG_1X1, html_8mib};

#[test]
#[ignore]
fn tl_perf_tool_overhead_p95() {
    let mut samples = Vec::new();
    for _ in 0..200 {
        let start = Instant::now();
        let outcome = image_understand(
            ImageUnderstandArgs {
                image_bytes: PNG_1X1,
                meta: sc_parser::api_image::ImageMeta::default(),
                options: None,
                vision_port: Some(&MockVisionPort::new_ok()),
            },
            ObservationLimits::default(),
        );
        assert!(matches!(outcome, ToolOutcome::Ok(_)));
        samples.push(start.elapsed());
    }
    samples.sort();
    let p95 = samples[samples.len() * 95 / 100];
    println!("tool_overhead_p95_ms={}", p95.as_millis());
}

#[test]
#[ignore]
fn tl_perf_no_second_buffer() {
    let bytes = html_8mib();
    assert_eq!(bytes.len(), 8_388_608);
    let outcome = source_parse(
        SourceParseArgs {
            bytes: &bytes,
            url: None,
            content_type: None,
            options: None,
        },
        ObservationLimits::default(),
    );
    match outcome {
        ToolOutcome::Ok(result) => assert_eq!(result.stats.input_bytes, 8_388_608),
        ToolOutcome::Err(error) => panic!("{}", error.code),
    }
}
