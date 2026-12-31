use crate::game::CatGame;

impl CatGame {
    pub fn next_rand_percent(&mut self) -> u64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.rng_state >> 32) % 100
    }

    pub fn trigger_effect(&mut self, text: String, color: [u8; 3], bounce: f32) {
        self.effect_text = Some(text);
        self.effect_color = color;
        self.effect_timer = 1.0;
        self.bounce = bounce;
    }

    pub fn update_timers(&mut self, dt: f32) {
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
    }
}
