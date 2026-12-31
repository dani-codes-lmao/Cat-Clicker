use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CatSkin {
    Default,
    BlackCat,
    WhiteCat,
    RedCat,
    GreenCat,
    BlueCat,
    PurpleCat,
    RichCat,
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
            CatSkin::RichCat,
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
            CatSkin::RichCat => "Rich Cat",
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
            CatSkin::RichCat => "+5 per click & 10% chance for +50 Gold Rush",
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
            CatSkin::RichCat => 5000,
        }
    }

    pub fn image<'a>(&self) -> egui::Image<'a> {
        match self {
            CatSkin::Default => egui::Image::new(egui::include_image!("../assets/cat.png")),
            CatSkin::BlackCat => egui::Image::new(egui::include_image!("../assets/blackcat.png")),
            CatSkin::WhiteCat => egui::Image::new(egui::include_image!("../assets/whitecat.png")),
            CatSkin::RedCat => egui::Image::new(egui::include_image!("../assets/redcat.png")),
            CatSkin::GreenCat => egui::Image::new(egui::include_image!("../assets/greencat.png")),
            CatSkin::BlueCat => egui::Image::new(egui::include_image!("../assets/bluecat.png")),
            CatSkin::PurpleCat => egui::Image::new(egui::include_image!("../assets/purplecat.png")),
            CatSkin::RichCat => egui::Image::new(egui::include_image!("../assets/richcat.png")),
        }
    }
}
