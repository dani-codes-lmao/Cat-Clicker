use crate::backgroundmusic::BackgroundMusic;
use crate::game::CatGame;
use crate::sound::SoundPlayer;
use crate::{arrow, nowplaying, resize, settings, shop, shopbutton, upgrades};
use eframe::egui;

pub fn draw_game(
    ctx: &egui::Context,
    game: &mut CatGame,
    sound: &SoundPlayer,
    music: &BackgroundMusic,
) {
    let dt = ctx.input(|i| i.unstable_dt).min(0.1);
    game.tick(dt);

    if game.unlock_timer > 0.0
        || game.bounce > 0.0
        || game.effect_timer > 0.0
        || game.has_passive_income()
    {
        ctx.request_repaint();
    }

    let popup_t = ctx.animate_bool(
        egui::Id::new("unlock_popup_anim"),
        game.unlock_popup.is_some(),
    );

    if popup_t > 0.01 {
        let slide_y = -60.0 + (popup_t * 84.0);
        egui::Area::new(egui::Id::new("unlock_toast_area"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, slide_y))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(45, 160, 95))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::symmetric(22.0, 12.0))
                    .show(ui, |ui| {
                        let name = game.unlock_popup.unwrap_or("New Skin");
                        ui.label(
                            egui::RichText::new(format!("Skin Unlocked: {}!", name))
                                .size(20.0)
                                .color(egui::Color32::WHITE)
                                .strong(),
                        );
                    });
            });
    }

    egui::Area::new(egui::Id::new("clicks_corner"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(20.0, 20.0))
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(format!("Total Clicks: {}", game.clicks)).size(20.0),
            );
        });

    nowplaying::draw_now_playing(ctx, music);
    settings::draw_settings(ctx, game, music);
    upgrades::draw_upgrades(ctx, game);
    arrow::draw_arrow(ctx, game);
    shop::draw_shop(ctx, game);

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                let total_height = 480.0;
                let top_offset = ((ui.available_height() - total_height) / 2.0).max(0.0);
                ui.add_space(top_offset);

                ui.heading(
                    egui::RichText::new(format!("Cat Points: {}", game.points)).size(36.0),
                );
                ui.add_space(20.0);

                let base_size = 300.0;
                let (slot_rect, response) =
                    ui.allocate_exact_size(egui::vec2(base_size, base_size), egui::Sense::click());

                let press_shrink = if response.is_pointer_button_down_on() {
                    0.92
                } else {
                    1.0
                };
                let bounce_wave = (game.bounce.min(1.0) * std::f32::consts::PI).sin()
                    * (0.14 * game.bounce.max(1.0));
                let scale = press_shrink + bounce_wave;

                let draw_rect =
                    egui::Rect::from_center_size(slot_rect.center(), slot_rect.size() * scale);

                resize::paint_cat(ui, game.current_skin, draw_rect);

                if response.clicked() {
                    game.pet_cat();
                    sound.play_meow(game.sfx_volume);
                }

                if let Some(text) = &game.effect_text {
                    if game.effect_timer > 0.0 {
                        let progress = 1.0 - game.effect_timer;
                        let float_pos =
                            slot_rect.center_top() + egui::vec2(0.0, -10.0 - progress * 45.0);
                        let alpha = (game.effect_timer.min(1.0) * 255.0) as u8;
                        let [r, g, b] = game.effect_color;
                        let font = egui::FontId::proportional(28.0);

                        ui.painter().text(
                            float_pos + egui::vec2(2.0, 2.0),
                            egui::Align2::CENTER_CENTER,
                            text,
                            font.clone(),
                            egui::Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
                        );
                        ui.painter().text(
                            float_pos,
                            egui::Align2::CENTER_CENTER,
                            text,
                            font,
                            egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
                        );
                    }
                }

                ui.add_space(20.0);
                ui.label(egui::RichText::new("Click the cat! (Press ESC to quit)").size(18.0));
                ui.add_space(16.0);
                shopbutton::draw_shop_button(ui, game);
            });
        });
    });
}
