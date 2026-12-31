use crate::cats::CatSkin;
use crate::game::CatGame;

impl CatGame {
    pub fn pet_cat(&mut self) {
        let roll = self.next_rand_percent();
        let bonus = self.click_power_lvl as u64;
        let crit_bonus = (self.crit_boost_lvl as u64) * 2;

        match self.current_skin {
            CatSkin::Default => {
                if crit_bonus > 0 && roll < crit_bonus {
                    let gain = (1 + bonus) * 5;
                    self.trigger_effect(format!("CRIT! +{}", gain), [255_u8, 210_u8, 45_u8], 1.4);
                    self.add_progress(gain, gain);
                } else {
                    self.bounce = 1.0;
                    self.add_progress(1 + bonus, 1 + bonus);
                }
            }
            CatSkin::BlackCat => {
                if roll < (5 + crit_bonus) {
                    let gain = (1 + bonus) * 10;
                    self.trigger_effect(
                        format!("CRITICAL! +{}", gain),
                        [255_u8, 210_u8, 45_u8],
                        1.45,
                    );
                    self.add_progress(gain, gain);
                } else {
                    self.bounce = 1.0;
                    self.add_progress(1 + bonus, 1 + bonus);
                }
            }
            CatSkin::WhiteCat => {
                let gain = 2 + bonus;
                self.bounce = 1.1;
                self.add_progress(gain, gain);
            }
            CatSkin::RedCat => {
                if self.combo_window > 0.0 {
                    self.combo_count = (self.combo_count + 1).min(5);
                } else {
                    self.combo_count = 1;
                }
                self.combo_window = 0.55;

                let gain = self.combo_count + bonus;
                if self.combo_count > 1 {
                    let text = format!("RAGE x{}! +{}", self.combo_count, gain);
                    self.trigger_effect(text, [255_u8, 95_u8, 95_u8], 1.2);
                } else {
                    self.bounce = 1.0;
                }
                self.add_progress(gain, gain);
            }
            CatSkin::GreenCat => {
                if roll < (15 + crit_bonus) {
                    let gain = 7 + bonus;
                    self.trigger_effect(format!("LUCKY! +{}", gain), [95_u8, 235_u8, 130_u8], 1.35);
                    self.add_progress(gain, gain);
                } else {
                    self.bounce = 1.0;
                    self.add_progress(1 + bonus, 1 + bonus);
                }
            }
            CatSkin::BlueCat => {
                self.bounce = 1.0;
                self.add_progress(1 + bonus, 1 + bonus);
            }
            CatSkin::PurpleCat => {
                if roll < (1 + crit_bonus) {
                    let gain = 100 + bonus;
                    self.trigger_effect(
                        format!("JACKPOT! +{}", gain),
                        [205_u8, 125_u8, 255_u8],
                        1.65,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 3 + bonus;
                    self.bounce = 1.15;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::RichCat => {
                if roll < (10 + crit_bonus) {
                    let gain = 50 + bonus;
                    self.trigger_effect(
                        format!("GOLD RUSH! +{}", gain),
                        [255_u8, 225_u8, 85_u8],
                        1.55,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 5 + bonus;
                    self.bounce = 1.2;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::PartyCat => {
                if roll < (20 + crit_bonus) {
                    let gain = 77 + bonus;
                    self.trigger_effect(
                        format!("CONFETTI! +{}", gain),
                        [255_u8, 110_u8, 215_u8],
                        1.6,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 8 + bonus;
                    self.bounce = 1.25;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::Cat2027 => {
                let roll_thousand = self.next_rand_percent() * 10 + (roll % 10);
                let threshold = 27 + (crit_bonus * 10);
                if roll_thousand < threshold {
                    let gain = 2027 + bonus;
                    self.trigger_effect(
                        format!("HAPPY 2027! +{}", gain),
                        [95_u8, 245_u8, 255_u8],
                        1.85,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 20 + bonus;
                    self.bounce = 1.3;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::KingCat => {
                let gain = 35 + bonus;
                self.bounce = 1.35;
                self.add_progress(gain, gain);
            }
            CatSkin::CyberCat => {
                if roll < (12 + crit_bonus) {
                    let gain = 600 + bonus;
                    self.trigger_effect(
                        format!("OVERDRIVE! +{}", gain),
                        [0_u8, 255_u8, 210_u8],
                        1.75,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 60 + bonus;
                    self.bounce = 1.3;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::WizardCat => {
                if roll < (8 + crit_bonus) {
                    let gain = (120 + bonus) * 3;
                    self.trigger_effect(
                        format!("ARCANE 3X! +{}", gain),
                        [180_u8, 130_u8, 255_u8],
                        1.8,
                    );
                    self.add_progress(gain, gain);
                } else {
                    let gain = 120 + bonus;
                    self.bounce = 1.35;
                    self.add_progress(gain, gain);
                }
            }
            CatSkin::CapybaraCat => {
                let gain = 250 + bonus;
                self.bounce = 1.25;
                self.add_progress(gain, gain);
            }
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.update_timers(dt);

        if self.has_passive_income() {
            self.auto_timer += dt;
            if self.auto_timer >= 1.0 {
                self.auto_timer -= 1.0;
                let skin_auto = match self.current_skin {
                    CatSkin::BlueCat => 2,
                    CatSkin::KingCat => 25,
                    CatSkin::CapybaraCat => 100,
                    _ => 0,
                };
                let auto_clicks = skin_auto + (self.auto_petter_lvl as u64);
                let treat_points = (self.golden_treats_lvl as u64) * 5;
                let total_points = auto_clicks + treat_points;

                if total_points > 0 {
                    let (label, color) = match self.current_skin {
                        CatSkin::KingCat => (
                            format!("ROYAL +{}", total_points),
                            [255_u8, 215_u8, 70_u8],
                        ),
                        CatSkin::CapybaraCat => (
                            format!("CHILL +{}", total_points),
                            [255_u8, 175_u8, 95_u8],
                        ),
                        _ => (
                            format!("AUTO +{}", total_points),
                            [95_u8, 195_u8, 255_u8],
                        ),
                    };
                    self.trigger_effect(label, color, 0.85);
                    self.add_progress(total_points, auto_clicks);
                }
            }
        } else {
            self.auto_timer = 0.0;
        }
    }
}
