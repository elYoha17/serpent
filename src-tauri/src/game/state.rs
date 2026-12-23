use super::snake::{Snake, initial_snake, MoveResult};
use super::position::Position;
use super::food::generate_food;
use super::direction::Direction;
use super::board::{WIDTH, HEIGHT, CELL_SIZE};

#[derive(Clone, Copy, serde::Serialize)]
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
        if matches!(self.status, GameStatus::Waiting) {
            self.status = GameStatus::Running;
        }
    }

    pub fn change_direction(&mut self, direction: Direction) {
        match self.status {
            GameStatus::Waiting => self.start(),

            GameStatus::Running => {
                self.snake.change_direction(direction);
            }

            GameStatus::Lost | GameStatus::Won => {}
        }
    }

    pub fn reset(&mut self) {
        if matches!(self.status, GameStatus::Lost | GameStatus::Won) {
            *self = Self::new();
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

    pub fn snapshot(&self) -> GameSnapshot {
        GameSnapshot {
            body: self.snake.body.clone(),
            food: self.food.clone(),
            score: self.score,
            status: self.status,
            width: WIDTH,
            height: HEIGHT,
            cell_size: CELL_SIZE,
        }
    }
}

#[derive(serde::Serialize)]
pub struct GameSnapshot {
    pub body: Vec<Position>,
    pub food: Option<Position>,
    pub score: u32,
    pub status: GameStatus,
    pub width: i32,
    pub height: i32,
    pub cell_size: i32,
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