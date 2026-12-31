use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CatSkin {
    Default,
    BlackCat,
    WhiteCat,
    RedCat,
    GreenCat,
    BlueCat,
    PurpleCat,
    RichCat,
    PartyCat,
    Cat2027,
    KingCat,
    CyberCat,
    WizardCat,
    CapybaraCat,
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
            CatSkin::PartyCat,
            CatSkin::Cat2027,
            CatSkin::KingCat,
            CatSkin::CyberCat,
            CatSkin::WizardCat,
            CatSkin::CapybaraCat,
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
            CatSkin::PartyCat => "Party Cat",
            CatSkin::Cat2027 => "2027 Cat",
            CatSkin::KingCat => "King Cat",
            CatSkin::CyberCat => "Cyber Cat",
            CatSkin::WizardCat => "Wizard Cat",
            CatSkin::CapybaraCat => "Capybara Cat",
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
            CatSkin::PartyCat => "+8 per click & 20% chance for +77 Confetti Pop",
            CatSkin::Cat2027 => "+20 per click & 2.7% chance for +2027 Fireworks",
            CatSkin::KingCat => "+35 per click & +25 Royal Tribute every second",
            CatSkin::CyberCat => "+60 per click & 12% chance for +600 Overdrive",
            CatSkin::WizardCat => "+120 per click & 8% chance for 3x Arcane Spell",
            CatSkin::CapybaraCat => "+250 per click & +100 Chill Vibes every second",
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
            CatSkin::PartyCat => 10000,
            CatSkin::Cat2027 => 20270,
            CatSkin::KingCat => 50000,
            CatSkin::CyberCat => 100000,
            CatSkin::WizardCat => 250000,
            CatSkin::CapybaraCat => 500000,
        }
    }

    pub fn bytes(&self) -> &'static [u8] {
        match self {
            CatSkin::Default => include_bytes!("../assets/cat.png"),
            CatSkin::BlackCat => include_bytes!("../assets/blackcat.png"),
            CatSkin::WhiteCat => include_bytes!("../assets/whitecat.png"),
            CatSkin::RedCat => include_bytes!("../assets/redcat.png"),
            CatSkin::GreenCat => include_bytes!("../assets/greencat.png"),
            CatSkin::BlueCat => include_bytes!("../assets/bluecat.png"),
            CatSkin::PurpleCat => include_bytes!("../assets/purplecat.png"),
            CatSkin::RichCat => include_bytes!("../assets/richcat.png"),
            CatSkin::PartyCat => include_bytes!("../assets/partycat.png"),
            CatSkin::Cat2027 => include_bytes!("../assets/2027cat.png"),
            CatSkin::KingCat => include_bytes!("../assets/kingcat.png"),
            CatSkin::CyberCat => include_bytes!("../assets/cybercat.png"),
            CatSkin::WizardCat => include_bytes!("../assets/wizardcat.png"),
            CatSkin::CapybaraCat => include_bytes!("../assets/capybaracat.png"),
        }
    }
}
