//! `im_limit_`：字节/像素/损坏/帧数/变异与选项边界。

#[path = "support/imagefix.rs"]
mod imagefix;

use sc_parser::api_image::{
    AlphaMode, ImageFailureCode, ImageMeta, ImageOptions, ImageOutcome, OutputImageFormat,
    preprocess,
};

fn code(bytes: &[u8], options: &ImageOptions) -> Option<ImageFailureCode> {
    match preprocess(bytes, &ImageMeta::default(), options) {
        Ok(_) => None,
        Err(failure) => Some(failure.code),
    }
}

#[test]
fn im_limit_bytes_boundary() {
    let bytes = imagefix::png(1, 1, false);
    let exact = ImageOptions {
        max_input_bytes: bytes.len(),
        ..ImageOptions::default()
    };
    assert_eq!(code(&bytes, &exact), None);
    let one_less = ImageOptions {
        max_input_bytes: bytes.len() - 1,
        ..ImageOptions::default()
    };
    assert_eq!(
        code(&bytes, &one_less),
        Some(ImageFailureCode::TooLargeBytes)
    );
}

#[test]
fn im_limit_pixels_boundary() {
    let pass = imagefix::jpeg_declared(6_000, 4_000);
    assert_ne!(
        code(&pass, &ImageOptions::default()),
        Some(ImageFailureCode::TooLargePixels)
    );
    let fail = imagefix::jpeg_declared(6_001, 4_000);
    assert_eq!(
        code(&fail, &ImageOptions::default()),
        Some(ImageFailureCode::TooLargePixels)
    );
}

#[test]
fn im_limit_corrupt_and_unsupported() {
    assert_eq!(
        code(&imagefix::truncated_png(), &ImageOptions::default()),
        Some(ImageFailureCode::DecodeFailed)
    );
    assert_eq!(
        code(&imagefix::heic_like(), &ImageOptions::default()),
        Some(ImageFailureCode::UnsupportedFormat)
    );
    assert_eq!(
        code(&[], &ImageOptions::default()),
        Some(ImageFailureCode::EmptyInput)
    );
}

#[test]
fn im_limit_frames() {
    let too_many = imagefix::gif(1_001);
    assert_eq!(
        code(&too_many, &ImageOptions::default()),
        Some(ImageFailureCode::TooManyFrames)
    );
    let allowed = imagefix::gif(1_000);
    assert_ne!(
        code(&allowed, &ImageOptions::default()),
        Some(ImageFailureCode::TooManyFrames)
    );
}

#[test]
fn im_limit_animated_gif_first_frame() {
    let bytes = imagefix::gif_animated();
    let normalized = match preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default()) {
        Ok(normalized) => normalized,
        Err(failure) => panic!("{:?}", failure.code),
    };
    assert_eq!(normalized.frame_count, 2);
    assert_eq!((normalized.width, normalized.height), (2, 2));
}

#[test]
fn im_limit_option_out_of_range() {
    let bytes = imagefix::png(1, 1, false);
    let bad = [
        ImageOptions {
            max_input_bytes: 0,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_pixels: 0,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_pixels: 100_000_001,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_long_edge: 63,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_long_edge: 8_193,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_frames: 0,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_output_chars: 0,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_output_bytes: 0,
            ..ImageOptions::default()
        },
        ImageOptions {
            max_warnings: 1_001,
            ..ImageOptions::default()
        },
        ImageOptions {
            alpha_mode: AlphaMode::Preserve,
            output_format: OutputImageFormat::Jpeg,
            ..ImageOptions::default()
        },
    ];
    for options in bad {
        assert_eq!(
            code(&bytes, &options),
            Some(ImageFailureCode::InvalidOption)
        );
    }
}

#[test]
fn im_limit_mutation_no_panic() {
    let base = imagefix::png(1, 1, false);
    let mut seed = 0x1234_5678u32;
    for _ in 0..1_000 {
        let mut bytes = base.clone();
        for _ in 0..3 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let index = (seed as usize) % bytes.len();
            bytes[index] ^= (seed >> 8) as u8;
        }
        let _ = preprocess(&bytes, &ImageMeta::default(), &ImageOptions::default());
    }
}

#[test]
fn im_limit_extract_keeps_failure_shape() {
    let outcome = sc_parser::api_image::extract(
        &imagefix::truncated_png(),
        &ImageMeta::default(),
        &ImageOptions::default(),
        None,
    );
    let failure = match outcome {
        ImageOutcome::Err(failure) => failure,
        ImageOutcome::Ok(_) => panic!("expected failure"),
    };
    assert_eq!(failure.code, ImageFailureCode::DecodeFailed);
    let stats = failure.stats.unwrap_or_default();
    assert_eq!(stats.source_format, sc_parser::api_image::SourceFormat::Png);
    assert!(!stats.preprocess_done);
}
