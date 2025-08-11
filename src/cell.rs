use colored::Colorize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Right,
    Left,
    Up,
    Down,
}

impl Direction {
    pub fn forward(&self) -> (isize, isize) {
        match self {
            Direction::Right => (1, 0),
            Direction::Left => (-1, 0),
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
        }
    }
    pub fn backward(&self) -> (isize, isize) {
        match self {
            Direction::Right => (-1, 0),
            Direction::Left => (1, 0),
            Direction::Up => (0, 1),
            Direction::Down => (0, -1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Generator(Direction),
    CWRotator,
    CCWRotator,
    Mover(Direction),
    Push,
    Immobile,
}

impl Cell {
    pub fn is_empty(&self) -> bool {
        matches!(self, Cell::Empty)
    }

    pub fn rotate_clockwise(&self) -> Cell {
        match self {
            Cell::Generator(direction) => {
                let new_direction = match direction {
                    Direction::Right => Direction::Down,
                    Direction::Down => Direction::Left,
                    Direction::Left => Direction::Up,
                    Direction::Up => Direction::Right,
                };
                Cell::Generator(new_direction)
            }
            Cell::Mover(direction) => {
                let new_direction = match direction {
                    Direction::Right => Direction::Down,
                    Direction::Down => Direction::Left,
                    Direction::Left => Direction::Up,
                    Direction::Up => Direction::Right,
                };
                Cell::Mover(new_direction)
            }
            _ => *self, // No rotation for other cells
        }
    }

    pub fn rotate_counterclockwise(&self) -> Cell {
        match self {
            Cell::Generator(direction) => {
                let new_direction = match direction {
                    Direction::Right => Direction::Up,
                    Direction::Up => Direction::Left,
                    Direction::Left => Direction::Down,
                    Direction::Down => Direction::Right,
                };
                Cell::Generator(new_direction)
            }
            Cell::Mover(direction) => {
                let new_direction = match direction {
                    Direction::Right => Direction::Up,
                    Direction::Up => Direction::Left,
                    Direction::Left => Direction::Down,
                    Direction::Down => Direction::Right,
                };
                Cell::Mover(new_direction)
            }
            _ => *self, // No rotation for other cells
        }
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Empty => write!(f, "{}", "..".dimmed()),
            Cell::Generator(direction) => {
                let symbol = match direction {
                    Direction::Right => "->",
                    Direction::Left => "<-",
                    Direction::Up => "-^",
                    Direction::Down => "v-",
                };
                write!(f, "{}", symbol.green())
            }
            Cell::CWRotator => write!(f, "{}", ".)".yellow()),
            Cell::CCWRotator => write!(f, "{}", "(.".cyan()),
            Cell::Mover(direction) => {
                let symbol = match direction {
                    Direction::Right => ".>",
                    Direction::Left => "<.",
                    Direction::Up => ".^",
                    Direction::Down => "v.",
                };
                write!(f, "{}", symbol.blue())
            }
            Cell::Push => write!(f, "{}", "##".black().on_yellow()),
            Cell::Immobile => write!(f, "{}", "##".black().on_white()),
        }
    }
}
