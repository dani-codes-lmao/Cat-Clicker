use crate::backgroundmusic::BackgroundMusic;
use eframe::egui;
use serde::Deserialize;
use std::sync::OnceLock;

const SONG_LIST_JSON: &str = include_str!("../assets/sounds/songlist.json");

#[derive(Deserialize)]
struct SongList {
    tracks: Vec<Track>,
}

#[derive(Deserialize)]
struct Track {
    title: String,
    timestamp: String,
    start_seconds: u64,
}

fn tracks() -> &'static [Track] {
    static TRACKS: OnceLock<Vec<Track>> = OnceLock::new();
    TRACKS
        .get_or_init(|| {
            serde_json::from_str::<SongList>(SONG_LIST_JSON)
                .map(|list| list.tracks)
                .unwrap_or_default()
        })
        .as_slice()
}

pub fn current_track(elapsed_secs: u64) -> Option<(&'static str, &'static str)> {
    tracks()
        .iter()
        .rev()
        .find(|t| elapsed_secs >= t.start_seconds)
        .map(|t| (t.title.as_str(), t.timestamp.as_str()))
}

pub fn draw_now_playing(ctx: &egui::Context, music: &BackgroundMusic) {
    let elapsed = music.elapsed_seconds();
    let Some((title, timestamp)) = current_track(elapsed) else {
        return;
    };

    egui::Area::new(egui::Id::new("now_playing_area"))
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(20.0, -20.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(32, 32, 32, 220))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(62, 62, 62)))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(14.0, 9.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Now Playing:")
                                .size(14.0)
                                .color(egui::Color32::from_rgb(76, 194, 255))
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} ({})", title, timestamp))
                                .size(14.0)
                                .color(egui::Color32::WHITE),
                        );
                    });
                });
        });
}
