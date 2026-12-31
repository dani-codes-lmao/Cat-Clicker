use crate::cats::CatSkin;
use crate::game::CatGame;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAGIC: &[u8; 8] = b"CATSAVE2";

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub points: u64,
    pub clicks: u64,
    pub current_skin: CatSkin,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub click_power_lvl: u32,
    pub auto_petter_lvl: u32,
    pub crit_boost_lvl: u32,
    pub golden_treats_lvl: u32,
    pub seen_upgrades: bool,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            points: 0,
            clicks: 0,
            current_skin: CatSkin::Default,
            music_volume: 0.35,
            sfx_volume: 0.85,
            click_power_lvl: 0,
            auto_petter_lvl: 0,
            crit_boost_lvl: 0,
            golden_treats_lvl: 0,
            seen_upgrades: false,
        }
    }
}

pub fn verify_secret_key(input: &str) -> bool {
    let build_secret = option_env!("CAT_CLICKER_SECRET_KEY").unwrap_or("LOCAL_DEV_KEY");
    !input.is_empty() && input == build_secret
}

fn derived_key() -> Vec<u8> {
    let build_secret = option_env!("CAT_CLICKER_SECRET_KEY").unwrap_or("LOCAL_DEV_KEY");
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default();
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_default();

    let combined = format!("{}:{}:{}", build_secret, user, host);
    let mut state = fnv1a_hash(combined.as_bytes());
    let mut key = Vec::with_capacity(64);

    for _ in 0..8 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        key.extend_from_slice(&state.to_le_bytes());
    }

    key
}

fn fnv1a_hash(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn keyed_checksum(data: &[u8], key: &[u8]) -> u64 {
    let mut mixed = Vec::with_capacity(key.len() * 2 + data.len());
    mixed.extend_from_slice(key);
    mixed.extend_from_slice(data);
    mixed.extend_from_slice(key);
    fnv1a_hash(&mixed)
}

fn xor_transform(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, &b)| b ^ key[i % key.len()] ^ ((i as u8).wrapping_mul(31)))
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

        let key = derived_key();
        let stored_hash = u64::from_le_bytes(bytes[8..16].try_into().unwrap_or([0; 8]));
        let decrypted = xor_transform(&bytes[16..], &key);

        if keyed_checksum(&decrypted, &key) != stored_hash {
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
            click_power_lvl: game.click_power_lvl,
            auto_petter_lvl: game.auto_petter_lvl,
            crit_boost_lvl: game.crit_boost_lvl,
            golden_treats_lvl: game.golden_treats_lvl,
            seen_upgrades: game.seen_upgrades,
        }
    }

    pub fn save(&self) {
        let path = Self::save_path();
        let Ok(raw_json) = serde_json::to_vec(self) else {
            return;
        };

        let key = derived_key();
        let hash = keyed_checksum(&raw_json, &key);
        let encrypted = xor_transform(&raw_json, &key);

        let mut out = Vec::with_capacity(16 + encrypted.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&hash.to_le_bytes());
        out.extend_from_slice(&encrypted);

        let _ = fs::write(path, out);
    }
}
