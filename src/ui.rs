use crate::game::CatGame;
use eframe::egui;

pub fn draw_game(ctx: &egui::Context, game: &mut CatGame) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                let total_height = 420.0;
                let top_offset = ((ui.available_height() - total_height) / 2.0).max(0.0);
                ui.add_space(top_offset);

                ui.heading(
                    egui::RichText::new(format!("Cat Points: {}", game.points)).size(36.0),
                );
                ui.add_space(20.0);

                let cat_image = egui::Image::new(egui::include_image!("../assets/cat.png"))
                    .max_size(egui::vec2(300.0, 300.0));

                let cat_button = egui::Button::image(cat_image).frame(false);
                let response = ui.add(cat_button);

                if response.clicked() {
                    game.pet_cat();
                }

                let text = format!("Clicks: {}", game.clicks);
                let font = egui::FontId::proportional(28.0);

                ui.painter().text(
                    response.rect.center() + egui::vec2(2.0, 2.0),
                    egui::Align2::CENTER_CENTER,
                    &text,
                    font.clone(),
                    egui::Color32::BLACK,
                );
                ui.painter().text(
                    response.rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &text,
                    font,
                    egui::Color32::WHITE,
                );

                ui.add_space(20.0);
                ui.label(egui::RichText::new("Click the cat! (Press ESC to quit)").size(18.0));
            });
        });
    });
}
