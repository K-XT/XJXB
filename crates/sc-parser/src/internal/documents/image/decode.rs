//! 职责：魔数判定、帧数防护与首帧解码（含 24 MP / 20 MiB 前置）。
//!
//! 本文件不做：不读 EXIF、不缩放、不编码、不做白底合成。

use std::io::Cursor;

use ::image::{ImageFormat, ImageReader, Limits};

use crate::api_image::{ImageFailureCode, SourceFormat};

/// 解码产物（未做方向/缩放）。
#[derive(Debug)]
pub(crate) struct Decoded {
    /// 解码图像（首帧）。
    pub(crate) image: ::image::DynamicImage,
    /// 来源格式。
    pub(crate) source: SourceFormat,
    /// 容器帧数（静态图为 1）。
    pub(crate) frame_count: u32,
    /// 声明宽。
    pub(crate) declared_width: u32,
    /// 声明高。
    pub(crate) declared_height: u32,
}

/// 按魔数判定格式；未知返回 `Unknown`。
pub(crate) fn sniff(bytes: &[u8]) -> SourceFormat {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        SourceFormat::Png
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        SourceFormat::Jpeg
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        SourceFormat::Webp
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        SourceFormat::Gif
    } else {
        SourceFormat::Unknown
    }
}

/// MIME 声明与嗅探格式一致；未知格式不判为不一致。
pub(crate) fn mime_matches(mime: &str, source: SourceFormat) -> bool {
    let expected = match source {
        SourceFormat::Png => "image/png",
        SourceFormat::Jpeg => "image/jpeg",
        SourceFormat::Webp => "image/webp",
        SourceFormat::Gif => "image/gif",
        SourceFormat::Unknown => return true,
    };
    let actual = mime.trim();
    actual.eq_ignore_ascii_case(expected)
        || (expected == "image/jpeg" && actual.eq_ignore_ascii_case("image/jpg"))
}

fn format_of(source: SourceFormat) -> Option<ImageFormat> {
    match source {
        SourceFormat::Png => Some(ImageFormat::Png),
        SourceFormat::Jpeg => Some(ImageFormat::Jpeg),
        SourceFormat::Webp => Some(ImageFormat::WebP),
        SourceFormat::Gif => Some(ImageFormat::Gif),
        SourceFormat::Unknown => None,
    }
}

/// GIF 图像描述符计数（不解析 LZW）。
fn gif_frames(bytes: &[u8]) -> u32 {
    if bytes.len() < 13 {
        return 1;
    }
    let packed = bytes[10];
    let mut position = 13usize;
    if packed & 0x80 != 0 {
        position += 3 * (1usize << (usize::from(packed & 0x07) + 1));
    }
    let mut count = 0u32;
    while position < bytes.len() {
        match bytes[position] {
            0x2C => {
                count = count.saturating_add(1);
                if position + 10 > bytes.len() {
                    break;
                }
                let local = bytes[position + 9];
                position += 10;
                if local & 0x80 != 0 {
                    position += 3 * (1usize << (usize::from(local & 0x07) + 1));
                }
                if position >= bytes.len() {
                    break;
                }
                position += 1;
                position = skip_sub_blocks(bytes, position);
            }
            0x21 => {
                position += 2;
                position = skip_sub_blocks(bytes, position);
            }
            0x3B => break,
            _ => position += 1,
        }
    }
    count.max(1)
}

fn skip_sub_blocks(bytes: &[u8], mut position: usize) -> usize {
    while position < bytes.len() {
        let size = usize::from(bytes[position]);
        position += 1;
        if size == 0 {
            break;
        }
        position = position.saturating_add(size);
    }
    position
}

/// WebP `ANMF` 块计数。
fn webp_frames(bytes: &[u8]) -> u32 {
    let mut position = 12usize;
    let mut count = 0u32;
    while position + 8 <= bytes.len() {
        let fourcc = &bytes[position..position + 4];
        let size = u32::from_le_bytes([
            bytes[position + 4],
            bytes[position + 5],
            bytes[position + 6],
            bytes[position + 7],
        ]) as usize;
        if fourcc == b"ANMF" {
            count = count.saturating_add(1);
        }
        let padded = size + (size & 1);
        position = position.saturating_add(8).saturating_add(padded);
    }
    count.max(1)
}

fn frame_count(bytes: &[u8], source: SourceFormat) -> u32 {
    match source {
        SourceFormat::Gif => gif_frames(bytes),
        SourceFormat::Webp => webp_frames(bytes),
        _ => 1,
    }
}

/// 从容器头读取声明尺寸（不解码像素）。
fn declared_size(bytes: &[u8], source: SourceFormat) -> Option<(u32, u32)> {
    match source {
        SourceFormat::Png => {
            if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
                return None;
            }
            Some((
                u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
                u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
            ))
        }
        SourceFormat::Gif => {
            if bytes.len() < 10 {
                return None;
            }
            Some((
                u32::from(u16::from_le_bytes([bytes[6], bytes[7]])),
                u32::from(u16::from_le_bytes([bytes[8], bytes[9]])),
            ))
        }
        SourceFormat::Webp => {
            if bytes.len() < 30 || &bytes[12..16] != b"VP8X" {
                return None;
            }
            Some((
                1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]),
                1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]),
            ))
        }
        SourceFormat::Jpeg => {
            let mut position = 2usize;
            while position + 9 <= bytes.len() {
                if bytes[position] != 0xFF {
                    position += 1;
                    continue;
                }
                let marker = bytes[position + 1];
                if marker == 0xD9 || marker == 0xDA {
                    break;
                }
                let sof = (0xC0..=0xCF).contains(&marker)
                    && marker != 0xC4
                    && marker != 0xC8
                    && marker != 0xCC;
                if sof {
                    let height =
                        u16::from_be_bytes([bytes[position + 5], bytes[position + 6]]) as u32;
                    let width =
                        u16::from_be_bytes([bytes[position + 7], bytes[position + 8]]) as u32;
                    return Some((width, height));
                }
                let length = usize::from(u16::from_be_bytes([
                    bytes[position + 2],
                    bytes[position + 3],
                ]));
                if length < 2 {
                    break;
                }
                position += 2 + length;
            }
            None
        }
        SourceFormat::Unknown => None,
    }
}

/// 前置字节/魔数/帧数/24 MP，再解码首帧。
pub(crate) fn decode(
    bytes: &[u8],
    max_input_bytes: usize,
    max_pixels: u64,
    max_frames: u32,
) -> Result<Decoded, ImageFailureCode> {
    if bytes.is_empty() {
        return Err(ImageFailureCode::EmptyInput);
    }
    if bytes.len() > max_input_bytes {
        return Err(ImageFailureCode::TooLargeBytes);
    }
    let source = sniff(bytes);
    let Some(format) = format_of(source) else {
        return Err(ImageFailureCode::UnsupportedFormat);
    };
    let frame_count = frame_count(bytes, source);
    if frame_count > max_frames {
        return Err(ImageFailureCode::TooManyFrames);
    }

    let declared = declared_size(bytes, source);
    if declared.is_some_and(|(width, height)| u64::from(width) * u64::from(height) > max_pixels) {
        return Err(ImageFailureCode::TooLargePixels);
    }

    let mut limits = Limits::default();
    limits.max_alloc = Some(max_pixels.saturating_mul(4).saturating_add(8 * 1024 * 1024));
    if let Some((width, height)) = declared {
        limits.max_image_width = Some(width.max(1));
        limits.max_image_height = Some(height.max(1));
    }
    let mut reader = ImageReader::new(Cursor::new(bytes));
    reader.set_format(format);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| ImageFailureCode::DecodeFailed)?;
    let (declared_width, declared_height) =
        declared.unwrap_or_else(|| (image.width(), image.height()));

    Ok(Decoded {
        image,
        source,
        frame_count,
        declared_width,
        declared_height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_1X1: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    fn gif_with_frames(frames: usize) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&[0x00, 0x00, 0x00]);
        for _ in 0..frames {
            bytes.extend_from_slice(&[0x2C]);
            bytes.extend_from_slice(&[0u8; 8]);
            bytes.push(0x00);
            bytes.push(0x02);
            bytes.push(0x00);
        }
        bytes.push(0x3B);
        bytes
    }

    fn webp_with_frames(frames: usize) -> Vec<u8> {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(b"WEBP");
        for _ in 0..frames {
            bytes.extend_from_slice(b"ANMF");
            bytes.extend_from_slice(&0u32.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn im_decode_sniff_png() {
        assert_eq!(sniff(PNG_1X1), SourceFormat::Png);
        assert_eq!(sniff(b"GIF89a"), SourceFormat::Gif);
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBP"), SourceFormat::Webp);
        assert_eq!(sniff(b"\xFF\xD8\xFF"), SourceFormat::Jpeg);
        assert_eq!(sniff(b"not-an-image"), SourceFormat::Unknown);
    }

    #[test]
    fn im_decode_png_ok() {
        let decoded = match decode(PNG_1X1, 20 * 1024 * 1024, 24_000_000, 1_000) {
            Ok(decoded) => decoded,
            Err(code) => panic!("{code:?}"),
        };
        assert_eq!(decoded.source, SourceFormat::Png);
        assert_eq!(decoded.frame_count, 1);
        assert_eq!((decoded.declared_width, decoded.declared_height), (1, 1));
        assert_eq!(decoded.image.width(), 1);
        assert_eq!(decoded.image.height(), 1);
    }

    #[test]
    fn im_decode_empty_input() {
        assert!(matches!(
            decode(&[], 20 * 1024 * 1024, 24_000_000, 1_000),
            Err(ImageFailureCode::EmptyInput)
        ));
    }

    #[test]
    fn im_decode_too_large_bytes() {
        assert!(matches!(
            decode(PNG_1X1, 16, 24_000_000, 1_000),
            Err(ImageFailureCode::TooLargeBytes)
        ));
    }

    #[test]
    fn im_decode_unsupported_format() {
        assert!(matches!(
            decode(b"not-an-image", 20 * 1024 * 1024, 24_000_000, 1_000),
            Err(ImageFailureCode::UnsupportedFormat)
        ));
    }

    #[test]
    fn im_decode_too_large_pixels() {
        assert!(matches!(
            decode(PNG_1X1, 20 * 1024 * 1024, 0, 1_000),
            Err(ImageFailureCode::TooLargePixels)
        ));
    }

    #[test]
    fn im_decode_corrupt_png() {
        let corrupt = &PNG_1X1[..20];
        assert!(matches!(
            decode(corrupt, 20 * 1024 * 1024, 24_000_000, 1_000),
            Err(ImageFailureCode::DecodeFailed)
        ));
    }

    #[test]
    fn im_decode_gif_frame_count() {
        assert_eq!(gif_frames(&gif_with_frames(1)), 1);
        assert_eq!(gif_frames(&gif_with_frames(3)), 3);
        assert!(matches!(
            decode(&gif_with_frames(3), 20 * 1024 * 1024, 24_000_000, 2),
            Err(ImageFailureCode::TooManyFrames)
        ));
    }

    #[test]
    fn im_decode_webp_frame_count() {
        assert_eq!(webp_frames(&webp_with_frames(1)), 1);
        assert_eq!(webp_frames(&webp_with_frames(2)), 2);
    }
}
