//! Application logo.
//!
//! The mark is embedded in the binary and keyed off its light background, so
//! the app stays a single portable executable with no external asset files.
//! It is used for the window icon, the notification-area icon and the in-app
//! brand mark.

use std::sync::OnceLock;

use image::{imageops::FilterType, Rgba, RgbaImage};

/// Transparent, tightly cropped 512×512 logo.
const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

/// Warm paper tone the logo was drawn against (fuji white).
const PAPER: [u8; 3] = [0xDC, 0xD7, 0xBA];

fn source() -> Option<&'static RgbaImage> {
    static SRC: OnceLock<Option<RgbaImage>> = OnceLock::new();
    SRC.get_or_init(|| image::load_from_memory(LOGO_PNG).ok().map(|i| i.to_rgba8()))
        .as_ref()
}

/// Transparent logo resampled to `size`×`size`.
pub fn logo_rgba(size: u32) -> Option<Vec<u8>> {
    let src = source()?;
    if size == src.width() && size == src.height() {
        return Some(src.as_raw().clone());
    }
    Some(image::imageops::resize(src, size, size, FilterType::Lanczos3).into_raw())
}

/// Coverage of a rounded square, anti-aliased with 4 sub-samples per axis.
fn corner_coverage(x: u32, y: u32, size: u32, radius: f32) -> f32 {
    let s = size as f32;
    let mut hits = 0.0;
    for sy in 0..2 {
        for sx in 0..2 {
            let px = x as f32 + (sx as f32 + 0.5) / 2.0;
            let py = y as f32 + (sy as f32 + 0.5) / 2.0;
            // Distance from the rounded-corner centre in the nearest corner.
            let cx = px.clamp(radius, s - radius);
            let cy = py.clamp(radius, s - radius);
            let dx = px - cx;
            let dy = py - cy;
            if (dx * dx + dy * dy).sqrt() <= radius {
                hits += 1.0;
            }
        }
    }
    hits / 4.0
}

/// The logo on a warm-paper rounded tile — reads on both light and dark
/// taskbars at notification-area sizes.
pub fn tiled_rgba(size: u32) -> Option<Vec<u8>> {
    let src = source()?;
    let inner = ((size as f32) * 0.84).round().max(1.0) as u32;
    let logo = image::imageops::resize(src, inner, inner, FilterType::Lanczos3);

    let radius = size as f32 * 0.30;
    let mut canvas = RgbaImage::from_pixel(size, size, Rgba([0, 0, 0, 0]));
    for y in 0..size {
        for x in 0..size {
            let cov = corner_coverage(x, y, size, radius);
            if cov > 0.0 {
                canvas.put_pixel(
                    x,
                    y,
                    Rgba([PAPER[0], PAPER[1], PAPER[2], (cov * 255.0).round() as u8]),
                );
            }
        }
    }
    let offset = ((size.saturating_sub(inner)) / 2) as i64;
    image::imageops::overlay(&mut canvas, &logo, offset, offset);
    Some(canvas.into_raw())
}

fn fallback_rgba(size: u32) -> Vec<u8> {
    // Solid brand-coloured square, used only if the embedded PNG cannot decode.
    let mut out = vec![0u8; (size * size * 4) as usize];
    for chunk in out.chunks_exact_mut(4) {
        chunk.copy_from_slice(&[0x7E, 0x9C, 0xD8, 0xFF]);
    }
    out
}

pub fn egui_icon(size: u32) -> egui::IconData {
    egui::IconData {
        rgba: tiled_rgba(size).unwrap_or_else(|| fallback_rgba(size)),
        width: size,
        height: size,
    }
}

pub fn tray_icon(size: u32) -> Option<tray_icon::Icon> {
    let rgba = tiled_rgba(size).unwrap_or_else(|| fallback_rgba(size));
    tray_icon::Icon::from_rgba(rgba, size, size).ok()
}

/// In-app logo texture, cached inside the egui context.
pub fn texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    const SIZE: u32 = 256;
    static TEX: OnceLock<Option<egui::TextureHandle>> = OnceLock::new();
    TEX.get_or_init(|| {
        let rgba = logo_rgba(SIZE)?;
        let image = egui::ColorImage::from_rgba_unmultiplied([SIZE as usize, SIZE as usize], &rgba);
        Some(ctx.load_texture("clamshell-logo", image, egui::TextureOptions::LINEAR))
    })
    .clone()
}

/// Paint the logo centred inside `rect`.
pub fn paint(ui: &egui::Ui, rect: egui::Rect) {
    let Some(tex) = texture(ui.ctx()) else {
        return;
    };
    ui.painter().image(
        tex.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
}
