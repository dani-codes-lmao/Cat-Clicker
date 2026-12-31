#![windows_subsystem = "windows"]

mod abilities;
mod arrow;
mod backgroundmusic;
mod cats;
mod effects;
mod game;
mod nowplaying;
mod resize;
mod save;
mod saveeditor;
mod settings;
mod shop;
mod shopbutton;
mod slider;
mod sound;
mod ui;
mod upgrades;

use backgroundmusic::BackgroundMusic;
use eframe::egui;
use game::CatGame;
use save::SaveData;
use sound::SoundPlayer;

struct CatApp {
    game: CatGame,
    sound: SoundPlayer,
    music: BackgroundMusic,
}

impl Default for CatApp {
    fn default() -> Self {
        let game = CatGame::new();
        let music = BackgroundMusic::new();
        music.set_volume(game.music_volume);

        Self {
            game,
            sound: SoundPlayer::new(),
            music,
        }
    }
}

impl eframe::App for CatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        ui::draw_game(ctx, &mut self.game, &self.sound, &self.music);
        self.game.save_if_needed();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        SaveData::from_game(&self.game).save();
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("Failed to load icon.png");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_maximized(true)
            .with_icon(icon),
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
