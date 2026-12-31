use crate::game::CatGame;
use crate::{shop, shopbutton};
use eframe::egui;

pub fn draw_game(ctx: &egui::Context, game: &mut CatGame) {
    egui::Area::new(egui::Id::new("clicks_corner"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(20.0, 20.0))
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(format!("Total Clicks: {}", game.clicks)).size(20.0),
            );
        });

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

                let cat_image = shop::skin_image(game.current_skin)
                    .max_size(egui::vec2(300.0, 300.0));

                let cat_button = egui::Button::image(cat_image).frame(false);

                if ui.add(cat_button).clicked() {
                    game.pet_cat();
                }

                ui.add_space(20.0);
                ui.label(egui::RichText::new("Click the cat! (Press ESC to quit)").size(18.0));
                ui.add_space(16.0);
                shopbutton::draw_shop_button(ui, game);
            });
        });
    });
}
