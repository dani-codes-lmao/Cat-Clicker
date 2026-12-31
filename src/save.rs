use crate::game::{CatGame, CatSkin};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAGIC: &[u8; 8] = b"CATSAVE1";
const SECRET_KEY: &[u8] = b"M3owCl1ck3r_S3cr3t_K3y_2026!";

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

fn fnv1a_hash(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn xor_transform(data: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, &b)| b ^ SECRET_KEY[i % SECRET_KEY.len()] ^ ((i as u8).wrapping_mul(31)))
        .collect()
}

impl SaveData {
    fn save_path() -> PathBuf {
        if let Ok(mut exe_path) = std::env::current_exe() {
            exe_path.pop();
            exe_path.push("cat_clicker.dat");
            return exe_path;
        }
        PathBuf::from("cat_clicker.dat")
    }

    pub fn load() -> Self {
        let path = Self::save_path();
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };

        if bytes.len() < 16 || &bytes[0..8] != MAGIC {
            return Self::default();
        }

        let stored_hash = u64::from_le_bytes(bytes[8..16].try_into().unwrap_or([0; 8]));
        let decrypted = xor_transform(&bytes[16..]);

        if fnv1a_hash(&decrypted) != stored_hash {
            return Self::default();
        }

        serde_json::from_slice(&decrypted).unwrap_or_default()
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
        let Ok(raw_json) = serde_json::to_vec(self) else {
            return;
        };

        let hash = fnv1a_hash(&raw_json);
        let encrypted = xor_transform(&raw_json);

        let mut out = Vec::with_capacity(16 + encrypted.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&hash.to_le_bytes());
        out.extend_from_slice(&encrypted);

        let _ = fs::write(path, out);
    }
}
