use crate::game::CatGame;
use eframe::egui;

pub fn draw_shop_button(ctx: &egui::Context, game: &mut CatGame) {
    egui::Area::new(egui::Id::new("shop_button_area"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-20.0, 20.0))
        .show(ctx, |ui| {
            let label = if game.shop_open { "Close Shop" } else { "Skins Shop" };
            let desired_size = egui::vec2(140.0, 44.0);
            let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

            let hover_t = ctx.animate_bool(response.id, response.hovered());
            let press_t = ctx.animate_bool(response.id.with("press"), response.is_pointer_button_down_on());

            let scale = 1.0 + (hover_t * 0.05) - (press_t * 0.04);
            let animated_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);

            let base_color = if game.shop_open {
                egui::Color32::from_rgb(190, 75, 75)
            } else {
                egui::Color32::from_rgb(65, 130, 210)
            };
            let hover_color = if game.shop_open {
                egui::Color32::from_rgb(220, 95, 95)
            } else {
                egui::Color32::from_rgb(85, 155, 240)
            };

            let fill = egui::Color32::from_rgb(
                egui::lerp(base_color.r() as f32..=hover_color.r() as f32, hover_t) as u8,
                egui::lerp(base_color.g() as f32..=hover_color.g() as f32, hover_t) as u8,
                egui::lerp(base_color.b() as f32..=hover_color.b() as f32, hover_t) as u8,
            );

            ui.painter().rect_filled(animated_rect, egui::Rounding::same(12.0), fill);
            ui.painter().text(
                animated_rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(18.0),
                egui::Color32::WHITE,
            );

            if response.clicked() {
                game.toggle_shop();
            }
        });
}
