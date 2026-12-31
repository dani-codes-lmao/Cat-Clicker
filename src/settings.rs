use crate::backgroundmusic::BackgroundMusic;
use crate::game::CatGame;
use crate::{saveeditor, slider};
use eframe::egui;

pub fn draw_settings(ctx: &egui::Context, game: &mut CatGame, music: &BackgroundMusic) {
    egui::Area::new(egui::Id::new("settings_button_area"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-20.0, 20.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::click());

            let hover_t = ctx.animate_bool(response.id, response.hovered());
            let press_t =
                ctx.animate_bool(response.id.with("press"), response.is_pointer_button_down_on());
            let scale = 1.0 + (hover_t * 0.08) - (press_t * 0.06);

            let draw_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);
            egui::Image::new(egui::include_image!("../assets/settings.png")).paint_at(ui, draw_rect);

            if response.clicked() {
                game.toggle_settings();
            }
        });

    let open_t = ctx.animate_bool(egui::Id::new("settings_panel_anim"), game.settings_open);
    if open_t <= 0.01 {
        return;
    }

    let offset_y = (1.0 - open_t) * -20.0;

    egui::Area::new(egui::Id::new("settings_panel_area"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-20.0, 72.0 + offset_y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(36, 36, 36))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(62, 62, 62)))
                .rounding(egui::Rounding::same(12.0))
                .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [52.0, 20.0],
                            egui::Label::new(
                                egui::RichText::new("Music")
                                    .size(16.0)
                                    .color(egui::Color32::WHITE),
                            ),
                        );

                        if slider::volume_slider(ui, &mut game.music_volume) {
                            music.set_volume(game.music_volume);
                            game.dirty = true;
                        }

                        ui.add_sized(
                            [42.0, 20.0],
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "{}%",
                                    (game.music_volume * 100.0).round() as u32
                                ))
                                .size(15.0)
                                .color(egui::Color32::from_rgb(210, 210, 210)),
                            ),
                        );
                    });

                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [52.0, 20.0],
                            egui::Label::new(
                                egui::RichText::new("Meow")
                                    .size(16.0)
                                    .color(egui::Color32::WHITE),
                            ),
                        );

                        if slider::volume_slider(ui, &mut game.sfx_volume) {
                            game.dirty = true;
                        }

                        ui.add_sized(
                            [42.0, 20.0],
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "{}%",
                                    (game.sfx_volume * 100.0).round() as u32
                                ))
                                .size(15.0)
                                .color(egui::Color32::from_rgb(210, 210, 210)),
                            ),
                        );
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);

                    saveeditor::draw_save_editor(ui, game);
                });
        });
}
