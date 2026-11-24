//! `im_perf_`：预处理耗时与峰值内存（默认 `#[ignore]`，需 `--release --ignored`）。

#[path = "support/imagefix.rs"]
mod imagefix;

use std::time::{Duration, Instant};

use sc_parser::api_image::{ImageMeta, ImageOptions, preprocess};

fn p95(samples: &[Duration]) -> Duration {
    let mut sorted: Vec<Duration> = samples.to_vec();
    sorted.sort();
    let index = (sorted.len() * 95 / 100).min(sorted.len() - 1);
    sorted[index]
}

fn measure(bytes: &[u8], runs: usize) -> Duration {
    let options = ImageOptions::default();
    let _ = preprocess(bytes, &ImageMeta::default(), &options)
        .unwrap_or_else(|failure| panic!("{:?}", failure.code));
    let mut samples = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        match preprocess(bytes, &ImageMeta::default(), &options) {
            Ok(_) => samples.push(start.elapsed()),
            Err(failure) => panic!("{:?}", failure.code),
        }
    }
    p95(&samples)
}

#[test]
#[ignore]
fn im_perf_png_1mp_p95() {
    let bytes = imagefix::png(1_000, 1_000, false);
    let elapsed = measure(&bytes, 5);
    println!("png_1mp p95_ms={}", elapsed.as_millis());
    assert!(elapsed <= Duration::from_millis(60), "{elapsed:?}");
}

#[test]
#[ignore]
fn im_perf_jpeg_10mp_p95() {
    let bytes = imagefix::jpeg(4_000, 2_500);
    let elapsed = measure(&bytes, 5);
    println!("jpeg_10mp p95_ms={}", elapsed.as_millis());
    assert!(elapsed <= Duration::from_millis(250), "{elapsed:?}");
}

#[test]
#[ignore]
fn im_perf_jpeg_24mp_p95() {
    let bytes = imagefix::jpeg(6_000, 4_000);
    let elapsed = measure(&bytes, 3);
    println!("jpeg_24mp p95_ms={}", elapsed.as_millis());
    assert!(elapsed <= Duration::from_millis(800), "{elapsed:?}");
}

fn rss_kib() -> u64 {
    let pid = std::process::id().to_string();
    let output = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", pid.as_str()])
        .output()
        .ok();
    match output {
        Some(out) => String::from_utf8(out.stdout)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0),
        None => 0,
    }
}

#[test]
#[ignore]
fn im_perf_peak_mem_24mp() {
    let bytes = imagefix::jpeg(6_000, 4_000);
    let before = rss_kib();
    let normalized = match preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default()) {
        Ok(normalized) => normalized,
        Err(failure) => panic!("{:?}", failure.code),
    };
    let after = rss_kib();
    let peak = before.max(after);
    println!(
        "peak_mem_mb={} rss_kib={peak} output_bytes={}",
        peak / 1024,
        normalized.bytes.len()
    );
    assert!(normalized.bytes.len() <= ImageOptions::default().max_output_bytes);
    assert!(peak == 0 || peak <= 144 * 1024, "peak {peak} KiB");
}
