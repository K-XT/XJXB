//! 职责：尺寸计算、面积平均缩放、透明合成与输出编码。
//!
//! 本文件不做：不解码、不读 EXIF、不做网络/模型。

use std::io::Cursor;

use ::image::codecs::jpeg::JpegEncoder;
use ::image::{DynamicImage, ExtendedColorType, ImageFormat, RgbaImage};

use crate::api_image::{
    AlphaMode, DEFAULT_JPEG_QUALITY, ImageFailureCode, ImageOptions, OutputImageFormat,
};

use super::decode::Decoded;

/// 编码产物（未装配来源/帧数/方向）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncodedPayload {
    /// 编码字节。
    pub(crate) bytes: Vec<u8>,
    /// 输出宽。
    pub(crate) width: u32,
    /// 输出高。
    pub(crate) height: u32,
    /// 是否含 alpha。
    pub(crate) alpha_present: bool,
    /// 缩放比例分子。
    pub(crate) scale_numerator: u32,
    /// 缩放比例分母。
    pub(crate) scale_denominator: u32,
}

/// half-up 取整的目标尺寸；长边 ≤ `long_edge` 时不放大。
pub(crate) fn target_size(width: u32, height: u32, long_edge: u32) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (width, height);
    }
    let longest = width.max(height);
    if longest <= long_edge {
        return (width, height);
    }
    let half_up = |value: u64, source: u64| -> u32 {
        uint_div_round(value * u64::from(long_edge), source).max(1) as u32
    };
    if width >= height {
        (long_edge, half_up(u64::from(height), u64::from(width)))
    } else {
        (half_up(u64::from(width), u64::from(height)), long_edge)
    }
}

fn uint_div_round(numerator: u64, denominator: u64) -> u64 {
    (numerator + denominator / 2) / denominator
}

fn gcd(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left.max(1)
}

/// 约分后的缩放比例。
fn scale_ratio(out_long: u32, in_long: u32) -> (u32, u32) {
    if in_long == 0 {
        return (1, 1);
    }
    let divisor = gcd(u64::from(out_long), u64::from(in_long));
    (
        (out_long / divisor as u32).max(1),
        (in_long / divisor as u32).max(1),
    )
}

/// 面积平均缩放（预乘 alpha 后归一）。
pub(crate) fn area_resize(source: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let source_width = u64::from(source.width());
    let source_height = u64::from(source.height());
    let target_width = u64::from(width);
    let target_height = u64::from(height);
    let raw = source.as_raw();
    let stride = source.width() as usize * 4;
    let mut output = vec![0u8; width as usize * height as usize * 4];
    for ty in 0..target_height {
        let y0 = ty * source_height / target_height;
        let y1 = ((ty + 1) * source_height)
            .div_ceil(target_height)
            .max(y0 + 1)
            .min(source_height);
        let out_row = ty as usize * width as usize * 4;
        for tx in 0..target_width {
            let x0 = tx * source_width / target_width;
            let x1 = ((tx + 1) * source_width)
                .div_ceil(target_width)
                .max(x0 + 1)
                .min(source_width);
            let mut sum = [0u64; 4];
            let mut count = 0u64;
            for sy in y0..y1 {
                let row = sy as usize * stride;
                for sx in x0..x1 {
                    let index = row + sx as usize * 4;
                    let alpha = u64::from(raw[index + 3]);
                    sum[0] += u64::from(raw[index]) * alpha;
                    sum[1] += u64::from(raw[index + 1]) * alpha;
                    sum[2] += u64::from(raw[index + 2]) * alpha;
                    sum[3] += alpha;
                    count += 1;
                }
            }
            let alpha_total = sum[3];
            let (red, green, blue, alpha) = (
                sum[0].checked_div(alpha_total).unwrap_or(0) as u8,
                sum[1].checked_div(alpha_total).unwrap_or(0) as u8,
                sum[2].checked_div(alpha_total).unwrap_or(0) as u8,
                alpha_total.checked_div(count.max(1)).unwrap_or(0) as u8,
            );
            let out = out_row + tx as usize * 4;
            output[out] = red;
            output[out + 1] = green;
            output[out + 2] = blue;
            output[out + 3] = alpha;
        }
    }
    RgbaImage::from_raw(width, height, output).unwrap_or_else(|| RgbaImage::new(width, height))
}

/// 白底合成；`Preserve` 时保持 alpha。
pub(crate) fn flatten(rgba: &mut RgbaImage, alpha_mode: AlphaMode) {
    if alpha_mode == AlphaMode::Preserve {
        return;
    }
    for pixel in rgba.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        let blend = |channel: u8| -> u8 {
            ((u16::from(channel) * alpha + 255 * (255 - alpha) + 127) / 255) as u8
        };
        pixel[0] = blend(pixel[0]);
        pixel[1] = blend(pixel[1]);
        pixel[2] = blend(pixel[2]);
        pixel[3] = 255;
    }
}

fn encode(image: &DynamicImage, format: OutputImageFormat) -> Result<Vec<u8>, ImageFailureCode> {
    let mut output = Vec::new();
    match format {
        OutputImageFormat::Jpeg => {
            let mut encoder = JpegEncoder::new_with_quality(&mut output, DEFAULT_JPEG_QUALITY);
            let encoded = match image {
                DynamicImage::ImageRgb8(rgb) => encoder.encode(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    ExtendedColorType::Rgb8,
                ),
                other => {
                    let rgb = other.to_rgb8();
                    encoder.encode(
                        rgb.as_raw(),
                        rgb.width(),
                        rgb.height(),
                        ExtendedColorType::Rgb8,
                    )
                }
            };
            encoded.map_err(|_| ImageFailureCode::DecodeFailed)?;
        }
        OutputImageFormat::Png => {
            image
                .write_to(&mut Cursor::new(&mut output), ImageFormat::Png)
                .map_err(|_| ImageFailureCode::DecodeFailed)?;
        }
    }
    Ok(output)
}

/// 转正 + 缩放 + alpha + 编码（供编排调用）。
pub(crate) fn normalize(
    decoded: Decoded,
    orientation: u8,
    options: &ImageOptions,
) -> Result<EncodedPayload, ImageFailureCode> {
    let source_has_alpha = decoded.image.color().has_alpha();
    let oriented = super::exif::apply(decoded.image, orientation);
    let source_width = oriented.width();
    let source_height = oriented.height();
    let (width, height) = target_size(source_width, source_height, options.max_long_edge);
    let resized = (width, height) != (source_width, source_height);
    let alpha_present = options.alpha_mode == AlphaMode::Preserve && source_has_alpha;
    let format = if options.alpha_mode == AlphaMode::Preserve {
        OutputImageFormat::Png
    } else {
        options.output_format
    };
    let encoded_image =
        if !resized && !source_has_alpha && options.alpha_mode == AlphaMode::FlattenWhite {
            oriented
        } else {
            let mut rgba = oriented.to_rgba8();
            if resized {
                rgba = area_resize(&rgba, width, height);
            }
            if options.alpha_mode == AlphaMode::FlattenWhite {
                flatten(&mut rgba, options.alpha_mode);
            }
            DynamicImage::ImageRgba8(rgba)
        };
    let bytes = encode(&encoded_image, format)?;
    if bytes.len() > options.max_output_bytes {
        return Err(ImageFailureCode::PayloadTooLarge);
    }
    let (scale_numerator, scale_denominator) =
        scale_ratio(width.max(height), source_width.max(source_height));
    Ok(EncodedPayload {
        bytes,
        width,
        height,
        alpha_present,
        scale_numerator,
        scale_denominator,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::image::Rgba;

    #[test]
    fn im_scale_target_size_no_upscale() {
        assert_eq!(target_size(1_001, 1_000, 1_600), (1_001, 1_000));
        assert_eq!(target_size(800, 600, 1_600), (800, 600));
        assert_eq!(target_size(1_600, 1_600, 1_600), (1_600, 1_600));
    }

    #[test]
    fn im_scale_target_size_boundary() {
        assert_eq!(target_size(1_601, 1_600, 1_600), (1_600, 1_599));
        assert_eq!(target_size(1_601, 800, 1_600), (1_600, 800));
        assert_eq!(target_size(4_000, 3_000, 1_600), (1_600, 1_200));
    }

    #[test]
    fn im_scale_target_size_flat_image() {
        assert_eq!(target_size(5_000, 1, 1_600), (1_600, 1));
        assert_eq!(target_size(1, 5_000, 1_600), (1, 1_600));
    }

    #[test]
    fn im_scale_ratio_reduced() {
        assert_eq!(scale_ratio(1_600, 1_600), (1, 1));
        assert_eq!(scale_ratio(1_600, 1_601), (1_600, 1_601));
        assert_eq!(scale_ratio(1_600, 5_000), (8, 25));
        assert_eq!(scale_ratio(1_200, 4_000), (3, 10));
    }

    #[test]
    fn im_scale_area_average_2x2_to_1x1() {
        let mut source = RgbaImage::new(2, 2);
        for (x, y, value) in [
            (0, 0, [0u8, 0, 0, 255]),
            (1, 0, [100, 100, 100, 255]),
            (0, 1, [200, 200, 200, 255]),
            (1, 1, [255, 255, 255, 255]),
        ] {
            source.put_pixel(x, y, Rgba(value));
        }
        let resized = area_resize(&source, 1, 1);
        let pixel = resized.get_pixel(0, 0);
        assert_eq!(pixel[3], 255);
        for channel in 0..3 {
            let expected = (100 + 200 + 255) / 4;
            assert!((i32::from(pixel[channel]) - expected).abs() <= 1);
        }
    }

    #[test]
    fn im_scale_flatten_white() {
        let mut rgba = RgbaImage::new(1, 1);
        rgba.put_pixel(0, 0, Rgba([255, 0, 0, 128]));
        flatten(&mut rgba, AlphaMode::FlattenWhite);
        let pixel = rgba.get_pixel(0, 0);
        assert_eq!(pixel[3], 255);
        assert!(i32::from(pixel[1]) >= 120 && i32::from(pixel[1]) <= 135);
    }

    #[test]
    fn im_scale_preserve_alpha() {
        let mut rgba = RgbaImage::new(1, 1);
        rgba.put_pixel(0, 0, Rgba([255, 0, 0, 128]));
        flatten(&mut rgba, AlphaMode::Preserve);
        assert_eq!(rgba.get_pixel(0, 0)[3], 128);
    }

    #[test]
    fn im_scale_encode_jpeg() {
        let image = DynamicImage::new_rgba8(4, 4);
        let bytes = match encode(&image, OutputImageFormat::Jpeg) {
            Ok(bytes) => bytes,
            Err(code) => panic!("{code:?}"),
        };
        assert!(bytes.starts_with(&[0xFF, 0xD8]));
    }

    #[test]
    fn im_scale_encode_png() {
        let image = DynamicImage::new_rgba8(4, 4);
        let bytes = match encode(&image, OutputImageFormat::Png) {
            Ok(bytes) => bytes,
            Err(code) => panic!("{code:?}"),
        };
        assert!(bytes.starts_with(b"\x89PNG"));
    }

    #[test]
    fn im_scale_payload_too_large() {
        let decoded = Decoded {
            image: DynamicImage::new_rgba8(64, 64),
            source: crate::api_image::SourceFormat::Png,
            frame_count: 1,
            declared_width: 64,
            declared_height: 64,
        };
        let options = ImageOptions {
            max_output_bytes: 1,
            ..ImageOptions::default()
        };
        assert!(matches!(
            normalize(decoded, 0, &options),
            Err(ImageFailureCode::PayloadTooLarge)
        ));
    }

    #[test]
    fn im_scale_normalize_metadata() {
        let decoded = Decoded {
            image: DynamicImage::new_rgba8(2_000, 1_000),
            source: crate::api_image::SourceFormat::Png,
            frame_count: 1,
            declared_width: 2_000,
            declared_height: 1_000,
        };
        let payload = match normalize(decoded, 0, &ImageOptions::default()) {
            Ok(payload) => payload,
            Err(code) => panic!("{code:?}"),
        };
        assert_eq!((payload.width, payload.height), (1_600, 800));
        assert_eq!((payload.scale_numerator, payload.scale_denominator), (4, 5));
        assert!(!payload.alpha_present);
    }
}
