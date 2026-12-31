use crate::cats::CatSkin;
use eframe::egui;
use image::GenericImageView;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn texture_cache() -> &'static Mutex<HashMap<CatSkin, egui::TextureHandle>> {
    static CACHE: OnceLock<Mutex<HashMap<CatSkin, egui::TextureHandle>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn square_texture(ctx: &egui::Context, skin: CatSkin) -> egui::TextureHandle {
    let mut cache = texture_cache().lock().unwrap();
    if let Some(tex) = cache.get(&skin) {
        return tex.clone();
    }

    let img = image::load_from_memory(skin.bytes()).expect("Failed to decode cat image");
    let (w, h) = img.dimensions();
    let side = w.max(h) as usize;
    let offset_x = (side - w as usize) / 2;
    let offset_y = (side - h as usize) / 2;

    let rgba = img.to_rgba8();
    let mut pixels = vec![egui::Color32::TRANSPARENT; side * side];

    for y in 0..h as usize {
        for x in 0..w as usize {
            let p = rgba.get_pixel(x as u32, y as u32);
            pixels[(y + offset_y) * side + (x + offset_x)] =
                egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]);
        }
    }

    let color_image = egui::ColorImage {
        size: [side, side],
        pixels,
    };

    let tex = ctx.load_texture(skin.name(), color_image, egui::TextureOptions::LINEAR);
    cache.insert(skin, tex.clone());
    tex
}

pub fn paint_cat(ui: &egui::Ui, skin: CatSkin, rect: egui::Rect) {
    let tex = square_texture(ui.ctx(), skin);
    egui::Image::new(&tex).paint_at(ui, rect);
}

pub fn add_cat_thumbnail(ui: &mut egui::Ui, skin: CatSkin, size: f32) {
    let tex = square_texture(ui.ctx(), skin);
    ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(size, size)));
}
