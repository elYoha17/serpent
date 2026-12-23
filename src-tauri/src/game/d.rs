// src/game/mod.rs

mod board;
mod direction;
mod position;
mod snake;
mod food;
mod state;

// end

// src/game/board.rs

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

// end

// src/game/direction.rs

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

// end

// src/game/position.rs

#[derive(PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

// end

// src/game/snake.rs

use super::board::{WIDTH, HEIGHT, contains};
use super::direction::Direction;
use super::position::Position;

pub struct Snake {
    pub body: Vec<Position>,
    pub direction: Direction,
    peding_direction: Option<Direction>,
}

impl Snake {
    fn next_head(&self) -> Position {
        let head = &self.body[0];

        let (dx, dy) = match self.direction {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };

        Position {
            x: head.x + dx,
            y: head.y + dy,
        }
    }

    pub fn change_direction(&mut self, direction: Direction) {
        if !self.direction.is_opposite(&direction) {
            self.peding_direction = Some(direction);
        }
    }

    pub fn advance(&mut self, food: &Position) -> MoveResult {
        if let Some(direction) = self.peding_direction.take() {
            self.direction = direction;
        }

        let next = self.next_head();

        if !contains(&next) || self.hits_body(&next) {
            return MoveResult::Collision;
        }

        let ate = &next == food;

        if ate {
            MoveResult::AteFood
        } else {
            self.body.pop();
            MoveResult::Moved
        }
    }

    fn hits_body(&self, position: &Position) -> bool {
        self.body[..self.body.len() - 1]
            .iter()
            .any(|segment| {
                segment.x == position.x && segment.y == position.y
            })
    }

    pub fn occupies(&self, position: &Position) -> bool {
        self.body.contains(position)
    }
}

pub enum MoveResult {
    Moved,
    AteFood,
    Collision,
}

pub fn initial_head() -> Position {
    Position {
        x: WIDTH / 2,
        y: HEIGHT / 2,
    }
}

pub fn initial_snake() -> Snake {
    let head = initial_head();

    Snake {
        body: vec![
            Position {x: head.x, y: head.y},
            Position {x: head.x - 1, y: head.y},
            Position {x: head.x - 2, y: head.y},
        ],
        direction: Direction::Right,
        peding_direction: None,
    }
}

// end

// src/game/food.rs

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

// end

// src/game/sate.rs

use super::snake::{Snake, initial_snake, MoveResult};
use super::position::Position;
use super::food::generate_food;
use super::direction::Direction;

pub enum GameStatus {
    Waiting,
    Running,
    Lost,
    Won,
}

pub struct Game {
    snake: Snake,
    food: Option<Position>,
    score: u32,
    status: GameStatus,
}

impl Game {
    pub fn new() -> Self {
        let snake = initial_snake();
        let food = generate_food(&snake);

        Self {
            snake,
            food,
            score: 0,
            status: GameStatus::Waiting,
        }
    }

    pub fn start(&mut self) {
        match self.status {
            GameStatus::Waiting => {
                self.status = GameStatus::Running;
            }
            GameStatus::Lost | GameStatus::Won => {
                *self = Self::new();
                self.status = GameStatus::Running;
            }
            GameStatus::Running => {}
        }
    }

    pub fn change_direction(&mut self, direction: Direction) {
        if matches!(self.status, GameStatus::Running) {
            self.snake.change_direction(direction);
        }
    }

    pub fn tick(&mut self) {
        if !matches!(self.status, GameStatus::Running) {
            return;
        }

        let Some(food) = self.food.as_ref() else {
            return;
        };

        match self.snake.advance(food) {
            MoveResult::Moved => {}

            MoveResult::AteFood => {
                self.score += 1;
                self.food = generate_food(&self.snake);

                if self.food.is_none() {
                    self.status = GameStatus::Won;
                }
            }

            MoveResult::Collision => {
                self.status = GameStatus::Lost;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_moves_right() {
        let mut game = Game::new();

        game.food = Some(Position { x:  0, y: 0 });
        game.start();
        game.tick();

        assert_eq!(game.snake.body[0].x, 16);
        assert_eq!(game.snake.body[0].y, 10);
        assert_eq!(game.snake.body.len(), 3);
    }
}

// end