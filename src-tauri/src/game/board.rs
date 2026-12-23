use super::position::Position;

pub const WIDTH: i32 = 30;
pub const HEIGHT: i32 = 20;
pub const CELL_SIZE: i32 = 20;

pub fn contains(position: &Position) -> bool {
    position.x >= 0
        && position.x < WIDTH
        && position.y >= 0
        && position.y < HEIGHT
}