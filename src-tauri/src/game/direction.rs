#[derive(serde::Deserialize)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn is_opposite(&self, other: &Direction) -> bool {
        match (self, other) {
            (Self::Up, Self::Down) => true,
            (Self::Down, Self::Up) => true,
            (Self::Left, Self::Right) => true,
            (Self::Right, Self::Left) => true,
            _ => false,
        }
    }
}