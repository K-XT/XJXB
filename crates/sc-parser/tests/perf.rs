//! 性能预算：release 下显式 `--ignored` 运行（SC3-A13）。
mod support;
use sc_parser::api::{ParseOptions, ParseOutcome, ParseRequest};
use std::time::Instant;
use support::{fixture, percentile, verdict};
fn parse(bytes: &[u8]) -> ParseOutcome {
    let request = ParseRequest {
        html_bytes: bytes,
        url: None,
        content_type: None,
        options: ParseOptions::default(),
    };
    sc_parser::pipeline::parse(&request)
}

#[test]
#[ignore]
fn perf_p95_p99() {
    let bytes = fixture::read("web/news_portal.html");
    let mut samples = Vec::with_capacity(100);

    for _ in 0..100 {
        let start = Instant::now();
        let _ = parse(&bytes);
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(|left, right| left.total_cmp(right));
    let p95 = percentile(&samples, 95);
    let p99 = percentile(&samples, 99);
    println!(
        "p95_ms={p95:.3} target=50 budget=200 verdict={}",
        verdict(p95, 200.0)
    );
    println!("p99_ms={p99:.3} budget=400 verdict={}", verdict(p99, 400.0));
    assert!(p95 <= 200.0, "p95={p95:.3} > 200");
    assert!(p99 <= 400.0, "p99={p99} > 400");
}
#[test]
#[ignore]
fn perf_batch10() {
    let pages = [
        "news_portal",
        "tech_blog",
        "wechat_long",
        "forum_qna",
        "docs_site",
        "wiki_entry",
        "product_page",
        "gov_notice",
        "indie_blog",
        "media_column",
    ];
    let total = Instant::now();
    for page in pages {
        let bytes = fixture::read(&format!("web/{page}.html"));
        let _ = parse(&bytes);
    }
    let elapsed = total.elapsed().as_secs_f64() * 1000.0;
    println!(
        "batch10_ms={elapsed:.3} budget=1500 verdict={}",
        verdict(elapsed, 1500.0)
    );
    assert!(elapsed <= 1500.0, "batch10={elapsed:.3} > 1500");
}
#[test]
#[ignore]
fn perf_peak_mem() {
    let mut input = Vec::with_capacity(1_048_576);
    input.extend_from_slice(b"<html><body><p>");
    input.resize(1_048_576 - 21, b' ');
    input.extend_from_slice(b"x</p></body></html>");
    let baseline = support::current_bytes();
    support::reset_peak();
    let _ = parse(&input);
    let used = support::peak_bytes().saturating_sub(baseline) as f64 / 1_048_576.0;
    println!(
        "peak_mem_mb={used:.3} budget=16 verdict={}",
        verdict(used, 16.0)
    );
    assert!(used <= 16.0, "peak_mem_mb={used:.3} > 16");
}
#[test]
#[ignore]
fn perf_single_target_50ms() {
    let bytes = fixture::read("web/media_column.html");
    let mut samples = Vec::with_capacity(50);
    for _ in 0..50 {
        let start = Instant::now();
        let _ = parse(&bytes);
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(|left, right| left.total_cmp(right));
    let p95 = percentile(&samples, 95);
    let label = if p95 <= 50.0 {
        "达标"
    } else if p95 <= 200.0 {
        "达门限未达目标"
    } else {
        "未通过"
    };
    println!("single_p95_ms={p95:.3} target=50 budget=200 verdict={label}");
    assert!(p95 <= 200.0, "single p95={p95:.3} > 200");
}
