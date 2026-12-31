use crate::save::SaveData;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CatSkin {
    Default,
    BlackCat,
}

impl CatSkin {
    pub fn all() -> &'static [CatSkin] {
        &[CatSkin::Default, CatSkin::BlackCat]
    }

    pub fn name(&self) -> &'static str {
        match self {
            CatSkin::Default => "Classic Cat",
            CatSkin::BlackCat => "Black Cat",
        }
    }

    pub fn required_clicks(&self) -> u64 {
        match self {
            CatSkin::Default => 0,
            CatSkin::BlackCat => 25,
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
    pub dirty: bool,
    pub dev_key_input: String,
    pub dev_unlocked: bool,
}

impl CatGame {
    pub fn new() -> Self {
        let data = SaveData::load();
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
            dirty: false,
            dev_key_input: String::new(),
            dev_unlocked: false,
        };

        if !game.is_unlocked(game.current_skin) {
            game.current_skin = CatSkin::Default;
        }

        game
    }

    pub fn pet_cat(&mut self) {
        self.points += 1;
        self.clicks += 1;
        self.bounce = 1.0;
        self.dirty = true;

        for &skin in CatSkin::all() {
            if skin.required_clicks() > 0 && self.clicks == skin.required_clicks() {
                self.unlock_popup = Some(skin.name());
                self.unlock_timer = 3.0;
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
