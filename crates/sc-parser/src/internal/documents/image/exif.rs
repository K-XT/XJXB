//! 职责：JPEG APP1 的 EXIF 方向读取与 8 方向变换。
//!
//! 本文件不做：不读 PNG `eXIf`/WebP `EXIF`（`IM-G-09`）、不缩放、不编码。

use ::image::DynamicImage;

/// 读取裸方向值；无标签、非法值或非 JPEG 时返回 `0`。
pub(crate) fn read_orientation(bytes: &[u8]) -> u8 {
    read_orientation_checked(bytes).0
}

/// 读取方向并区分「标签存在但非法」。
pub(crate) fn read_orientation_checked(bytes: &[u8]) -> (u8, bool) {
    if !bytes.starts_with(b"\xFF\xD8") {
        return (0, false);
    }
    let mut offset = 2;
    while offset + 4 <= bytes.len() {
        if bytes[offset] != 0xFF {
            offset += 1;
            continue;
        }
        let marker = bytes[offset + 1];
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        let Some(len_bytes) = bytes.get(offset + 2..offset + 4) else {
            break;
        };
        let len = usize::from(u16::from_be_bytes([len_bytes[0], len_bytes[1]]));
        if len < 2 {
            break;
        }
        let start = offset + 4;
        let end = offset + 2 + len;
        let tag = (marker == 0xE1)
            .then(|| bytes.get(start..end))
            .flatten()
            .filter(|chunk| chunk.starts_with(b"Exif\0\0"))
            .and_then(|chunk| tiff_orientation(&chunk[6..]));
        if let Some(value) = tag {
            return if (1..=8).contains(&value) {
                (value as u8, false)
            } else {
                (0, true)
            };
        }
        offset = end;
    }
    (0, false)
}

fn tiff_orientation(tiff: &[u8]) -> Option<u16> {
    let little = tiff.starts_with(b"II");
    if !little && !tiff.starts_with(b"MM") {
        return None;
    }
    let u16_at = |offset: usize| -> Option<u16> {
        let bytes = tiff.get(offset..offset.checked_add(2)?)?;
        Some(if little {
            u16::from_le_bytes([bytes[0], bytes[1]])
        } else {
            u16::from_be_bytes([bytes[0], bytes[1]])
        })
    };
    let u32_at = |offset: usize| -> Option<u32> {
        let bytes = tiff.get(offset..offset.checked_add(4)?)?;
        Some(if little {
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        } else {
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        })
    };
    if u16_at(2)? != 42 {
        return None;
    }
    let ifd0 = u32_at(4)? as usize;
    let count = usize::from(u16_at(ifd0)?);
    for index in 0..count {
        let entry = ifd0.checked_add(2)?.checked_add(index.checked_mul(12)?)?;
        if u16_at(entry)? == 0x0112 {
            return u16_at(entry.checked_add(8)?);
        }
    }
    None
}

/// 应用方向；0 或越界值原样返回。
pub(crate) fn apply(image: DynamicImage, orientation: u8) -> DynamicImage {
    match orientation {
        2 => image.fliph(),
        3 => image.rotate180(),
        4 => image.flipv(),
        5 => image.rotate90().fliph(),
        6 => image.rotate90(),
        7 => image.rotate90().flipv(),
        8 => image.rotate270(),
        _ => image,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg_with_orientation(value: u16) -> Vec<u8> {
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
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpeg.extend_from_slice(&(app1.len() as u16 + 2).to_be_bytes());
        jpeg.extend_from_slice(&app1);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        jpeg
    }

    #[test]
    fn im_exif_eight_orientations() {
        for value in 1u16..=8 {
            assert_eq!(read_orientation(&jpeg_with_orientation(value)), value as u8);
        }
    }

    #[test]
    fn im_exif_no_app1_returns_zero() {
        assert_eq!(read_orientation(&[0xFF, 0xD8, 0xFF, 0xD9]), 0);
    }

    #[test]
    fn im_exif_non_jpeg_returns_zero() {
        assert_eq!(read_orientation(b"\x89PNG\r\n\x1a\n"), 0);
    }

    #[test]
    fn im_exif_invalid_value_returns_zero() {
        for value in [0u16, 9, 65_535] {
            let (applied, invalid) = read_orientation_checked(&jpeg_with_orientation(value));
            assert_eq!(applied, 0);
            assert!(invalid);
        }
        assert_eq!(
            read_orientation_checked(&jpeg_with_orientation(1)),
            (1, false)
        );
        assert_eq!(read_orientation_checked(b"\x89PNG\r\n\x1a\n"), (0, false));
    }

    #[test]
    fn im_exif_big_endian() {
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"MM");
        tiff.extend_from_slice(&42u16.to_be_bytes());
        tiff.extend_from_slice(&8u32.to_be_bytes());
        tiff.extend_from_slice(&1u16.to_be_bytes());
        tiff.extend_from_slice(&0x0112u16.to_be_bytes());
        tiff.extend_from_slice(&3u16.to_be_bytes());
        tiff.extend_from_slice(&1u32.to_be_bytes());
        tiff.extend_from_slice(&6u16.to_be_bytes());
        tiff.extend_from_slice(&0u16.to_be_bytes());
        tiff.extend_from_slice(&0u32.to_be_bytes());
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(&tiff);
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpeg.extend_from_slice(&(app1.len() as u16 + 2).to_be_bytes());
        jpeg.extend_from_slice(&app1);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        assert_eq!(read_orientation(&jpeg), 6);
    }

    #[test]
    fn im_exif_apply_dimensions() {
        for (orientation, width, height) in [
            (0u8, 2, 1),
            (1, 2, 1),
            (2, 2, 1),
            (3, 2, 1),
            (4, 2, 1),
            (5, 1, 2),
            (6, 1, 2),
            (7, 1, 2),
            (8, 1, 2),
            (9, 2, 1),
        ] {
            let image = DynamicImage::new_rgba8(2, 1);
            let applied = apply(image, orientation);
            assert_eq!((applied.width(), applied.height()), (width, height));
        }
    }
}
