//! Player heads for the account list, cut out of the skin locally.
//!
//! Many launchers load heads from third-party services, which tells them the player's UUID and IP address.
//! Here the skin comes from Mojang's texture server (which the game contacts anyway) and the face is cut out
//! on this computer.

use std::io::Cursor;
use std::time::Duration;

use image::{imageops, DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};

use crate::error::{coded, Result};
use crate::{fsutil, icon, Ctx};

/// The face (with hat layer) of a skin, scaled up without blurring.
pub fn face_png(skin: &[u8], size: u32) -> Result<Vec<u8>> {
    let skin = icon::decode(skin)?;
    let (w, h) = skin.dimensions();
    if w < 64 || h < 32 {
        return Err(coded("image.unsupported", "not a skin"));
    }
    let scale = w / 64;
    let rgba = skin.to_rgba8();
    let mut face = RgbaImage::new(8, 8);
    for y in 0..8 {
        for x in 0..8 {
            let base = *rgba.get_pixel((8 + x) * scale, (8 + y) * scale);
            let hat = *rgba.get_pixel((40 + x) * scale, (8 + y) * scale);
            face.put_pixel(x, y, blend(base, hat));
        }
    }
    let big = imageops::resize(&face, size, size, imageops::FilterType::Nearest);
    let mut out = Vec::new();
    DynamicImage::ImageRgba8(big).write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
    Ok(out)
}

fn blend(base: Rgba<u8>, top: Rgba<u8>) -> Rgba<u8> {
    let a = top[3] as u32;
    let mix = |b: u8, t: u8| ((t as u32 * a + b as u32 * (255 - a)) / 255) as u8;
    Rgba([mix(base[0], top[0]), mix(base[1], top[1]), mix(base[2], top[2]), 255])
}

/// The head of an account as a data URL, cached for a week.
pub async fn avatar(ctx: &Ctx, uuid: &str, skin_url: &str) -> Result<String> {
    if !uuid.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return Err(coded("auth.invalid", "bad uuid"));
    }
    let cache = ctx.paths.cache().join("avatars").join(format!("{uuid}.png"));
    let fresh = std::fs::metadata(&cache)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < Duration::from_secs(7 * 24 * 3600));
    if fresh {
        if let Ok(png) = std::fs::read(&cache) {
            return Ok(icon::png_data_url(&png));
        }
    }
    // Mojang hands out http:// links; the same server speaks HTTPS.
    let url = skin_url.replacen("http://", "https://", 1);
    if !url.starts_with("https://textures.minecraft.net/") {
        return Err(coded("auth.invalid", "unexpected skin server"));
    }
    let skin = crate::http::get_bytes(&ctx.http, &url).await?;
    let png = face_png(&skin, 64)?;
    fsutil::write_atomic(&cache, &png)?;
    Ok(icon::png_data_url(&png))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_with_hat() {
        let mut skin = RgbaImage::new(64, 64);
        for y in 8..16 {
            for x in 8..16 {
                skin.put_pixel(x, y, Rgba([200, 0, 0, 255]));
            }
        }
        // hat covers the top-left pixel only
        skin.put_pixel(40, 8, Rgba([0, 0, 255, 255]));
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(skin).write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let face = icon::decode(&face_png(&png, 16).unwrap()).unwrap().to_rgba8();
        assert_eq!(face.dimensions(), (16, 16));
        assert_eq!(*face.get_pixel(0, 0), Rgba([0, 0, 255, 255]));
        assert_eq!(*face.get_pixel(15, 15), Rgba([200, 0, 0, 255]));
    }
}
