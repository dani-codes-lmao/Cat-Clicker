use crate::cats::CatSkin;
use crate::save::SaveData;
use crate::upgrades::UpgradeKind;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct CatGame {
    pub points: u64,
    pub clicks: u64,
    pub current_skin: CatSkin,
    pub shop_open: bool,
    pub settings_open: bool,
    pub upgrades_open: bool,
    pub seen_upgrades: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub click_power_lvl: u32,
    pub auto_petter_lvl: u32,
    pub crit_boost_lvl: u32,
    pub golden_treats_lvl: u32,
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
    pub dev_prompt_open: bool,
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
            upgrades_open: false,
            seen_upgrades: data.seen_upgrades,
            music_volume: data.music_volume.clamp(0.0, 1.0),
            sfx_volume: data.sfx_volume.clamp(0.0, 1.0),
            click_power_lvl: data.click_power_lvl,
            auto_petter_lvl: data.auto_petter_lvl,
            crit_boost_lvl: data.crit_boost_lvl,
            golden_treats_lvl: data.golden_treats_lvl,
            unlock_popup: None,
            unlock_timer: 0.0,
            bounce: 0.0,
            effect_text: None,
            effect_color: [0u8; 3],
            effect_timer: 0.0,
            combo_count: 0,
            combo_window: 0.0,
            auto_timer: 0.0,
            rng_state: seed ^ 0x5bf03635,
            dirty: false,
            dev_prompt_open: false,
            dev_key_input: String::new(),
            dev_unlocked: false,
        };

        if !game.is_unlocked(game.current_skin) {
            game.current_skin = CatSkin::Default;
        }

        game
    }

    pub fn upgrade_level(&self, kind: UpgradeKind) -> u32 {
        match kind {
            UpgradeKind::ClickPower => self.click_power_lvl,
            UpgradeKind::AutoPetter => self.auto_petter_lvl,
            UpgradeKind::CritBoost => self.crit_boost_lvl,
            UpgradeKind::GoldenTreats => self.golden_treats_lvl,
        }
    }

    pub fn buy_upgrade(&mut self, kind: UpgradeKind) {
        let level = self.upgrade_level(kind);
        let cost = kind.cost(level);
        if self.points >= cost {
            self.points -= cost;
            match kind {
                UpgradeKind::ClickPower => self.click_power_lvl += 1,
                UpgradeKind::AutoPetter => self.auto_petter_lvl += 1,
                UpgradeKind::CritBoost => self.crit_boost_lvl += 1,
                UpgradeKind::GoldenTreats => self.golden_treats_lvl += 1,
            }
            self.dirty = true;
        }
    }

    pub fn add_progress(&mut self, points_gain: u64, clicks_gain: u64) {
        let prev_clicks = self.clicks;
        self.points += points_gain;
        self.clicks += clicks_gain;
        self.dirty = true;

        for &skin in CatSkin::all() {
            let req = skin.required_clicks();
            if req > 0 && prev_clicks < req && self.clicks >= req {
                self.unlock_popup = Some(skin.name());
                self.unlock_timer = 3.0;
            }
        }
    }

    pub fn has_passive_income(&self) -> bool {
        self.current_skin == CatSkin::BlueCat
            || self.current_skin == CatSkin::KingCat
            || self.current_skin == CatSkin::CapybaraCat
            || self.auto_petter_lvl > 0
            || self.golden_treats_lvl > 0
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

    pub fn toggle_upgrades(&mut self) {
        self.upgrades_open = !self.upgrades_open;
        if self.upgrades_open && !self.seen_upgrades {
            self.seen_upgrades = true;
            self.dirty = true;
        }
    }

    pub fn save_if_needed(&mut self) {
        if self.dirty {
            SaveData::from_game(self).save();
            self.dirty = false;
        }
    }
}
