mod game;
mod ui;

use eframe::egui;
use game::CatGame;

struct CatApp {
    game: CatGame,
}

impl Default for CatApp {
    fn default() -> Self {
        Self {
            game: CatGame::new(),
        }
    }
}

impl eframe::App for CatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::draw_game(ctx, &mut self.game);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([360.0, 380.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Cat Clicker",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(CatApp::default()))
        }),
    )
}
