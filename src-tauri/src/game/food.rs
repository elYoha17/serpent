use rand::seq::IteratorRandom;

use super::board::{WIDTH, HEIGHT};
use super::position::Position;
use super::snake::Snake;

fn free_positions(snake: &Snake) -> Vec<Position> {
    let mut positions = Vec::new();

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let position = Position {x, y};

            if !snake.occupies(&position) {
                positions.push(position);
            }
        }
    }

    positions
}

pub fn generate_food(snake: &Snake) -> Option<Position> {
    free_positions(snake)
        .into_iter()
        .choose(&mut rand::rng())
}