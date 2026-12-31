use crate::game::CatGame;
use eframe::egui;

pub fn draw_game(ctx: &egui::Context, game: &mut CatGame) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(25.0);
            ui.heading(format!("Cat Points: {}", game.points));
            ui.add_space(20.0);

            let cat_image = egui::Image::new(egui::include_image!("../assets/cat.png"))
                .max_size(egui::vec2(200.0, 200.0));

            let cat_button = egui::Button::image(cat_image).frame(false);

            if ui.add(cat_button).clicked() {
                game.pet_cat();
            }

            ui.add_space(15.0);
            ui.label("Click the cat!");
        });
    });
}
