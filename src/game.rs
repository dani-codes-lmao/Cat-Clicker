use crate::save::SaveData;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CatSkin {
    Default,
    BlackCat,
    WhiteCat,
    RedCat,
    GreenCat,
    BlueCat,
    PurpleCat,
}

impl CatSkin {
    pub fn all() -> &'static [CatSkin] {
        &[
            CatSkin::Default,
            CatSkin::BlackCat,
            CatSkin::WhiteCat,
            CatSkin::RedCat,
            CatSkin::GreenCat,
            CatSkin::BlueCat,
            CatSkin::PurpleCat,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            CatSkin::Default => "Classic Cat",
            CatSkin::BlackCat => "Black Cat",
            CatSkin::WhiteCat => "White Cat",
            CatSkin::RedCat => "Red Cat",
            CatSkin::GreenCat => "Green Cat",
            CatSkin::BlueCat => "Blue Cat",
            CatSkin::PurpleCat => "Purple Cat",
        }
    }

    pub fn ability(&self) -> &'static str {
        match self {
            CatSkin::Default => "Standard petting (+1)",
            CatSkin::BlackCat => "5% chance for x10 Critical Click (+10)",
            CatSkin::WhiteCat => "Every click gives +2",
            CatSkin::RedCat => "Fast clicks build Rage Combo (up to +5)",
            CatSkin::GreenCat => "15% chance for +7 Lucky Clover",
            CatSkin::BlueCat => "Auto-pets +2 every second",
            CatSkin::PurpleCat => "+3 per click & 1% chance for +100 Jackpot",
        }
    }

    pub fn required_clicks(&self) -> u64 {
        match self {
            CatSkin::Default => 0,
            CatSkin::BlackCat => 25,
            CatSkin::WhiteCat => 100,
            CatSkin::RedCat => 250,
            CatSkin::GreenCat => 500,
            CatSkin::BlueCat => 1000,
            CatSkin::PurpleCat => 2500,
        }
    }
}

pub struct CatGame {
    pub points: u64,
    pub clicks: u64,
    pub current_skin: CatSkin,
    pub shop_open: bool,
    pub settings_open: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub unlock_popup: Option<&'static str>,
    pub unlock_timer: f32,
    pub bounce: f32,
    pub effect_text: Option<String>,
    pub effect_color: [u8; 3],
    pub effect_timer: f32,
    pub combo_count: u64,
    pub combo_window: f32,
    pub auto_timer: f32,
    pub rng_state: u64,
    pub dirty: bool,
    pub dev_key_input: String,
    pub dev_unlocked: bool,
}

impl CatGame {
    pub fn new() -> Self {
        let data = SaveData::load();
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e3779b97f4a7c15);

        let mut game = Self {
            points: data.points,
            clicks: data.clicks,
            current_skin: data.current_skin,
            shop_open: false,
            settings_open: false,
            music_volume: data.music_volume.clamp(0.0, 1.0),
            sfx_volume: data.sfx_volume.clamp(0.0, 1.0),
            unlock_popup: None,
            unlock_timer: 0.0,
            bounce: 0.0,
            effect_text: None,
            effect_color:,
            effect_timer: 0.0,
            combo_count: 0,
            combo_window: 0.0,
            auto_timer: 0.0,
            rng_state: seed ^ 0x5bf03635,
            dirty: false,
            dev_key_input: String::new(),
            dev_unlocked: false,
        };

        if !game.is_unlocked(game.current_skin) {
            game.current_skin = CatSkin::Default;
        }

        game
    }

    fn next_rand_percent(&mut self) -> u64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.rng_state >> 32) % 100
    }

    fn add_progress(&mut self, amount: u64) {
        let prev_clicks = self.clicks;
        self.points += amount;
        self.clicks += amount;
        self.dirty = true;

        for &skin in CatSkin::all() {
            let req = skin.required_clicks();
            if req > 0 && prev_clicks < req && self.clicks >= req {
                self.unlock_popup = Some(skin.name());
                self.unlock_timer = 3.0;
            }
        }
    }

    fn trigger_effect(&mut self, text: String, color: [u8; 3], bounce: f32) {
        self.effect_text = Some(text);
        self.effect_color = color;
        self.effect_timer = 1.0;
        self.bounce = bounce;
    }

    pub fn pet_cat(&mut self) {
        let roll = self.next_rand_percent();

        match self.current_skin {
            CatSkin::Default => {
                self.bounce = 1.0;
                self.add_progress(1);
            }
            CatSkin::BlackCat => {
                if roll < 5 {
                    self.trigger_effect("CRITICAL! +10".to_string(), [255, 210, 45], 1.45);
                    self.add_progress(10);
                } else {
                    self.bounce = 1.0;
                    self.add_progress(1);
                }
            }
            CatSkin::WhiteCat => {
                self.bounce = 1.1;
                self.add_progress(2);
            }
            CatSkin::RedCat => {
                if self.combo_window > 0.0 {
                    self.combo_count = (self.combo_count + 1).min(5);
                } else {
                    self.combo_count = 1;
                }
                self.combo_window = 0.55;

                if self.combo_count > 1 {
                    let text = format!("RAGE x{}! +{}", self.combo_count, self.combo_count);
                    self.trigger_effect(text, [255, 95, 95], 1.2);
                } else {
                    self.bounce = 1.0;
                }
                self.add_progress(self.combo_count);
            }
            CatSkin::GreenCat => {
                if roll < 15 {
                    self.trigger_effect("LUCKY! +7".to_string(), [95, 235, 130], 1.35);
                    self.add_progress(7);
                } else {
                    self.bounce = 1.0;
                    self.add_progress(1);
                }
            }
            CatSkin::BlueCat => {
                self.bounce = 1.0;
                self.add_progress(1);
            }
            CatSkin::PurpleCat => {
                if roll < 1 {
                    self.trigger_effect("JACKPOT! +100".to_string(), [205, 125, 255], 1.65);
                    self.add_progress(100);
                } else {
                    self.bounce = 1.15;
                    self.add_progress(3);
                }
            }
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.unlock_timer > 0.0 {
            self.unlock_timer = (self.unlock_timer - dt).max(0.0);
            if self.unlock_timer == 0.0 {
                self.unlock_popup = None;
            }
        }

        if self.bounce > 0.0 {
            self.bounce = (self.bounce - dt * 5.0).max(0.0);
        }

        if self.effect_timer > 0.0 {
            self.effect_timer = (self.effect_timer - dt).max(0.0);
            if self.effect_timer == 0.0 {
                self.effect_text = None;
            }
        }

        if self.combo_window > 0.0 {
            self.combo_window = (self.combo_window - dt).max(0.0);
            if self.combo_window == 0.0 {
                self.combo_count = 0;
            }
        }

        if self.current_skin == CatSkin::BlueCat {
            self.auto_timer += dt;
            if self.auto_timer >= 1.0 {
                self.auto_timer -= 1.0;
                self.trigger_effect("AUTO +2".to_string(), [95, 195, 255], 0.85);
                self.add_progress(2);
            }
        } else {
            self.auto_timer = 0.0;
        }
    }

    pub fn is_unlocked(&self, skin: CatSkin) -> bool {
        self.clicks >= skin.required_clicks()
    }

    pub fn equip_skin(&mut self, skin: CatSkin) {
        if self.is_unlocked(skin) && self.current_skin != skin {
            self.current_skin = skin;
            self.dirty = true;
        }
    }

    pub fn toggle_shop(&mut self) {
        self.shop_open = !self.shop_open;
    }

    pub fn toggle_settings(&mut self) {
        self.settings_open = !self.settings_open;
    }

    pub fn save_if_needed(&mut self) {
        if self.dirty {
            SaveData::from_game(self).save();
            self.dirty = false;
        }
    }
}
