#[derive(Clone, Copy, PartialEq, Eq)]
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
}

impl CatGame {
    pub fn new() -> Self {
        Self {
            points: 0,
            clicks: 0,
            current_skin: CatSkin::Default,
            shop_open: false,
        }
    }

    pub fn pet_cat(&mut self) {
        self.points += 1;
        self.clicks += 1;
    }

    pub fn is_unlocked(&self, skin: CatSkin) -> bool {
        self.clicks >= skin.required_clicks()
    }

    pub fn equip_skin(&mut self, skin: CatSkin) {
        if self.is_unlocked(skin) {
            self.current_skin = skin;
        }
    }

    pub fn toggle_shop(&mut self) {
        self.shop_open = !self.shop_open;
    }
}
