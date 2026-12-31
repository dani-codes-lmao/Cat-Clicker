pub struct CatGame {
    pub points: u64,
}

impl CatGame {
    pub fn new() -> Self {
        Self { points: 0 }
    }

    pub fn pet_cat(&mut self) {
        self.points += 1;
    }
}
