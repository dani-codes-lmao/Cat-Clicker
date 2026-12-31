use crate::game::{CatGame, CatSkin};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
pub struct SaveData {
    pub points: u64,
    pub clicks: u64,
    pub current_skin: CatSkin,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            points: 0,
            clicks: 0,
            current_skin: CatSkin::Default,
            music_volume: 0.35,
            sfx_volume: 0.85,
        }
    }
}

impl SaveData {
    fn save_path() -> PathBuf {
        if let Ok(mut exe_path) = std::env::current_exe() {
            exe_path.pop();
            exe_path.push("cat_clicker_save.json");
            return exe_path;
        }
        PathBuf::from("cat_clicker_save.json")
    }

    pub fn load() -> Self {
        let path = Self::save_path();
        fs::read_to_string(path)
            .ok()
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_default()
    }

    pub fn from_game(game: &CatGame) -> Self {
        Self {
            points: game.points,
            clicks: game.clicks,
            current_skin: game.current_skin,
            music_volume: game.music_volume,
            sfx_volume: game.sfx_volume,
        }
    }

    pub fn save(&self) {
        let path = Self::save_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
