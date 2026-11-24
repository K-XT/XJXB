//! 内存合成图片夹具：不写盘、不联网、确定性。
//!
//! 供 `im_limits`/`im_perf` 复用；所有字节均由代码生成。

#![allow(dead_code)]

use std::io::Cursor;

use image::codecs::gif::GifEncoder;
use image::{DynamicImage, ExtendedColorType, Frame, ImageFormat, RgbaImage};

/// 合成 PNG（`rgba=true` 时带 alpha）。
pub fn png(width: u32, height: u32, rgba: bool) -> Vec<u8> {
    let image = if rgba {
        DynamicImage::new_rgba8(width, height)
    } else {
        DynamicImage::new_rgb8(width, height)
    };
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .unwrap_or_else(|error| panic!("{error}"));
    bytes
}

/// 合成基线 JPEG。
pub fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    DynamicImage::new_rgb8(width, height)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
        .unwrap_or_else(|error| panic!("{error}"));
    bytes
}

/// 合成无损 WebP；编码器不可用时返回 None。
pub fn webp(width: u32, height: u32) -> Option<Vec<u8>> {
    let image = DynamicImage::new_rgb8(width, height).to_rgb8();
    let mut bytes = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut cursor(&mut bytes))
        .encode(image.as_raw(), width, height, ExtendedColorType::Rgb8)
        .ok()?;
    Some(bytes)
}

fn cursor(bytes: &mut Vec<u8>) -> Cursor<&mut Vec<u8>> {
    Cursor::new(bytes)
}

/// 合成 `frames` 帧 GIF（结构合法，像素数据为空）。
pub fn gif(frames: usize) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&[0x00, 0x00, 0x00]);
    for _ in 0..frames {
        bytes.push(0x2C);
        bytes.extend_from_slice(&[0u8; 8]);
        bytes.push(0x00);
        bytes.push(0x02);
        bytes.push(0x00);
    }
    bytes.push(0x3B);
    bytes
}

/// 用 `GifEncoder` 合成 2 帧动画（真实可解码）。
pub fn gif_animated() -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut bytes);
        for value in [0u8, 255] {
            let mut frame = RgbaImage::new(2, 2);
            for pixel in frame.pixels_mut() {
                *pixel = image::Rgba([value, 0, 0, 255]);
            }
            encoder
                .encode_frame(Frame::new(frame))
                .unwrap_or_else(|error| panic!("{error}"));
        }
    }
    bytes
}

/// 仅含 SOF0/EOI 的 JPEG：可读声明尺寸但不含扫描数据。
pub fn jpeg_declared(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08];
    bytes.extend_from_slice(&(height as u16).to_be_bytes());
    bytes.extend_from_slice(&(width as u16).to_be_bytes());
    bytes.extend_from_slice(&[0x03, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00, 0x03, 0x11, 0x00]);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}


/// 在基线 JPEG 前插入 APP1 方向标签（`value` 1..=8）。
pub fn jpeg_with_orientation(value: u16) -> Vec<u8> {
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II");
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&value.to_le_bytes());
    tiff.extend_from_slice(&0u16.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend_from_slice(&tiff);
    let base = jpeg(2, 1);
    let mut jpeg = base[..2].to_vec();
    jpeg.extend_from_slice(&[0xFF, 0xE1]);
    jpeg.extend_from_slice(&(app1.len() as u16 + 2).to_be_bytes());
    jpeg.extend_from_slice(&app1);
    jpeg.extend_from_slice(&base[2..]);
    jpeg
}

/// 截断 PNG（20 字节）。
pub fn truncated_png() -> Vec<u8> {
    png(1, 1, false).into_iter().take(20).collect()
}

/// 不支持格式（HEIC 品牌）。
pub fn heic_like() -> Vec<u8> {
    let mut bytes = vec![0u8; 12];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"heic");
    bytes
}
