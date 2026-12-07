//! Pictures: instance icons uploaded by the user, mod and pack icons, all turned into small PNGs.
//!
//! Every uploaded picture is decoded and encoded again, which drops EXIF data such as GPS position or camera
//! model before anything is stored.

use std::io::Cursor;
use std::path::Path;

use base64::Engine;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, Limits};

use crate::error::{coded, Result};
use crate::instances::{self, Instance};
use crate::{fsutil, Paths};

/// Uploads larger than this are refused.
pub const MAX_UPLOAD: u64 = 25 * 1024 * 1024;
pub const INSTANCE_ICON_SIZE: u32 = 256;

pub fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(10_000);
    limits.max_image_height = Some(10_000);
    limits.max_alloc = Some(512 * 1024 * 1024);
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    if reader.format().is_none() {
        return Err(coded("image.unsupported", "not a picture (PNG, JPEG, WebP, GIF or BMP)"));
    }
    reader.limits(limits);
    Ok(reader.decode()?)
}

/// A square `size`x`size` PNG: cropped to the middle, pixel art kept sharp.
pub fn square_png(image: &DynamicImage, size: u32) -> Result<Vec<u8>> {
    let (w, h) = image.dimensions();
    let filter = if w.min(h) <= 128 { FilterType::Nearest } else { FilterType::Lanczos3 };
    let square = image.resize_to_fill(size, size, filter);
    let mut out = Vec::new();
    square.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
    Ok(out)
}

/// Fits into `size`x`size` without cropping (for mod icons and pack pictures).
pub fn thumbnail_png(bytes: &[u8], size: u32) -> Result<Vec<u8>> {
    let image = decode(bytes)?;
    let (w, h) = image.dimensions();
    let image = if w > size || h > size {
        let filter = if w.min(h) <= 128 { FilterType::Nearest } else { FilterType::Triangle };
        image.resize(size, size, filter)
    } else {
        image
    };
    let mut out = Vec::new();
    image.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
    Ok(out)
}

pub fn png_data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

fn icon_path(paths: &Paths, id: &str) -> std::path::PathBuf {
    paths.instance(id).join("icon.png")
}

/// Sets an instance's picture from a file the user picked.
pub fn set_instance_icon(paths: &Paths, id: &str, source: &Path) -> Result<Instance> {
    let size = std::fs::metadata(source)?.len();
    if size > MAX_UPLOAD {
        return Err(coded("image.too_large", "picture is larger than 25 MB"));
    }
    set_instance_icon_bytes(paths, id, &std::fs::read(source)?)
}

/// Sets an instance's picture from bytes (e.g. dropped from a browser).
pub fn set_instance_icon_bytes(paths: &Paths, id: &str, bytes: &[u8]) -> Result<Instance> {
    if bytes.len() as u64 > MAX_UPLOAD {
        return Err(coded("image.too_large", "picture is larger than 25 MB"));
    }
    let mut instance = instances::load(paths, id)?;
    let png = square_png(&decode(bytes)?, INSTANCE_ICON_SIZE)?;
    fsutil::write_atomic(&icon_path(paths, id), &png)?;
    instance.icon = "custom".into();
    instances::save(paths, &instance)?;
    Ok(instance)
}

/// Back to a built-in icon; the custom picture is deleted.
pub fn set_instance_preset(paths: &Paths, id: &str, preset: &str) -> Result<Instance> {
    if !instances::ICONS.contains(&preset) {
        return Err(coded("image.unknown_preset", format!("no icon {preset}")));
    }
    let mut instance = instances::load(paths, id)?;
    fsutil::remove_all(&icon_path(paths, id))?;
    instance.icon = preset.into();
    instances::save(paths, &instance)?;
    Ok(instance)
}

/// The custom picture of an instance as a data URL.
pub fn instance_icon(paths: &Paths, id: &str) -> Option<String> {
    instances::check_id(id).ok()?;
    std::fs::read(icon_path(paths, id)).ok().map(|png| png_data_url(&png))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::{create, Loader, NewInstance};

    fn jpeg_with_exif() -> Vec<u8> {
        // A 300x200 JPEG, then an APP1/EXIF segment spliced in after the SOI marker.
        let img = DynamicImage::new_rgb8(300, 200);
        let mut jpeg = Vec::new();
        img.write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg).unwrap();
        let exif = b"Exif\0\0GPSLatitude=52.52 secret-camera";
        let len = (exif.len() + 2) as u16;
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1, (len >> 8) as u8, len as u8];
        out.extend_from_slice(exif);
        out.extend_from_slice(&jpeg[2..]);
        out
    }

    #[test]
    fn instance_icon_is_square_png_without_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let inst = create(
            &paths,
            NewInstance {
                name: "A".into(),
                game_version: "1.21.11".into(),
                loader: Loader::Fabric,
                loader_version: None,
                icon: None,
            },
        )
        .unwrap();
        let src = dir.path().join("photo.jpg");
        let bytes = jpeg_with_exif();
        assert!(bytes.windows(11).any(|w| w == b"GPSLatitude"));
        std::fs::write(&src, &bytes).unwrap();

        let updated = set_instance_icon(&paths, &inst.id, &src).unwrap();
        assert_eq!(updated.icon, "custom");
        let png = std::fs::read(paths.instance(&inst.id).join("icon.png")).unwrap();
        assert!(!png.windows(11).any(|w| w == b"GPSLatitude"));
        assert!(!png.windows(13).any(|w| w == b"secret-camera"));
        let back = decode(&png).unwrap();
        assert_eq!(back.dimensions(), (256, 256));
        assert!(instance_icon(&paths, &inst.id).unwrap().starts_with("data:image/png;base64,"));

        let reset = set_instance_preset(&paths, &inst.id, "anchor").unwrap();
        assert_eq!(reset.icon, "anchor");
        assert!(instance_icon(&paths, &inst.id).is_none());

        std::fs::write(&src, b"not a picture").unwrap();
        assert_eq!(set_instance_icon(&paths, &inst.id, &src).unwrap_err().code(), "image.unsupported");
    }

    #[test]
    fn thumbnails() {
        let img = DynamicImage::new_rgba8(512, 256);
        let mut png = Vec::new();
        img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let thumb = decode(&thumbnail_png(&png, 64).unwrap()).unwrap();
        assert_eq!(thumb.dimensions(), (64, 32));
    }
}
