use crate::backgroundmusic::BackgroundMusic;
use crate::cats::CatSkin;
use crate::game::CatGame;
use crate::save;
use eframe::egui;

fn volume_slider(ui: &mut egui::Ui, value: &mut f32) -> bool {
    let desired_size = egui::vec2(210.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click_and_drag());

    let mut changed = false;
    let pad = 11.0;
    let track_left = rect.left() + pad;
    let track_right = rect.right() - pad;
    let track_width = (track_right - track_left).max(1.0);

    if let Some(pos) = response.interact_pointer_pos() {
        let new_val = ((pos.x - track_left) / track_width).clamp(0.0, 1.0);
        if (new_val - *value).abs() > f32::EPSILON {
            *value = new_val;
            changed = true;
        }
    }

    let center_y = rect.center().y;
    let thumb_x = track_left + (*value * track_width);
    let track_height = 4.0;

    let accent_blue = egui::Color32::from_rgb(76, 194, 255);
    let inactive_gray = egui::Color32::from_rgb(150, 150, 150);
    let ring_dark = egui::Color32::from_rgb(56, 56, 56);

    let right_rect = egui::Rect::from_min_max(
        egui::pos2(thumb_x, center_y - track_height / 2.0),
        egui::pos2(track_right, center_y + track_height / 2.0),
    );
    ui.painter()
        .rect_filled(right_rect, egui::Rounding::same(2.0), inactive_gray);

    let left_rect = egui::Rect::from_min_max(
        egui::pos2(track_left, center_y - track_height / 2.0),
        egui::pos2(thumb_x, center_y + track_height / 2.0),
    );
    ui.painter()
        .rect_filled(left_rect, egui::Rounding::same(2.0), accent_blue);

    let hover_t = ui
        .ctx()
        .animate_bool(response.id, response.hovered() || response.dragged());
    let inner_radius = 5.5 + (hover_t * 1.5);

    ui.painter()
        .circle_filled(egui::pos2(thumb_x, center_y), 10.0, ring_dark);
    ui.painter()
        .circle_filled(egui::pos2(thumb_x, center_y), inner_radius, accent_blue);

    changed
}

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

                        if volume_slider(ui, &mut game.music_volume) {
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

                        if volume_slider(ui, &mut game.sfx_volume) {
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

                    if !game.dev_unlocked {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("v0.1.0")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(95, 95, 95)),
                            );
                            ui.add_space(8.0);
                            let key_edit = egui::TextEdit::singleline(&mut game.dev_key_input)
                                .password(true)
                                .desired_width(215.0)
                                .frame(false);
                            if ui.add(key_edit).changed()
                                && save::verify_secret_key(&game.dev_key_input)
                            {
                                game.dev_unlocked = true;
                                game.dev_key_input.clear();
                            }
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Save Editor")
                                    .size(14.0)
                                    .color(egui::Color32::from_rgb(76, 194, 255))
                                    .strong(),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Lock").clicked() {
                                    game.dev_unlocked = false;
                                }
                            });
                        });

                        ui.add_space(6.0);

                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [52.0, 20.0],
                                egui::Label::new(
                                    egui::RichText::new("Points")
                                        .size(14.0)
                                        .color(egui::Color32::WHITE),
                                ),
                            );
                            if ui
                                .add(egui::DragValue::new(&mut game.points).speed(10))
                                .changed()
                            {
                                game.dirty = true;
                            }
                        });

                        ui.add_space(4.0);

                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [52.0, 20.0],
                                egui::Label::new(
                                    egui::RichText::new("Clicks")
                                        .size(14.0)
                                        .color(egui::Color32::WHITE),
                                ),
                            );
                            if ui
                                .add(egui::DragValue::new(&mut game.clicks).speed(10))
                                .changed()
                            {
                                if !game.is_unlocked(game.current_skin) {
                                    game.current_skin = CatSkin::Default;
                                }
                                game.dirty = true;
                            }
                        });
                    }
                });
        });
}
