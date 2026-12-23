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

        self.body.insert(0, next);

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