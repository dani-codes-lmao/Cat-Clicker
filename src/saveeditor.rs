use crate::cats::CatSkin;
use crate::game::CatGame;
use crate::save;
use eframe::egui;

pub fn draw_save_editor(ui: &mut egui::Ui, game: &mut CatGame) {
    if !game.dev_unlocked {
        ui.horizontal(|ui| {
            let ver_resp = ui.add(
                egui::Label::new(
                    egui::RichText::new("v0.1.0")
                        .size(11.0)
                        .color(egui::Color32::from_rgb(95, 95, 95)),
                )
                .selectable(false)
                .sense(egui::Sense::click()),
            );

            if ver_resp.double_clicked() {
                game.dev_prompt_open = !game.dev_prompt_open;
                game.dev_key_input.clear();
            }

            if game.dev_prompt_open {
                ui.add_space(8.0);
                let key_edit = egui::TextEdit::singleline(&mut game.dev_key_input)
                    .password(true)
                    .hint_text("Secret key")
                    .desired_width(180.0);
                let edit_resp = ui.add(key_edit);

                if ver_resp.double_clicked() {
                    edit_resp.request_focus();
                }

                if edit_resp.changed() && save::verify_secret_key(&game.dev_key_input) {
                    game.dev_unlocked = true;
                    game.dev_prompt_open = false;
                    game.dev_key_input.clear();
                }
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
                    game.dev_prompt_open = false;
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
}
