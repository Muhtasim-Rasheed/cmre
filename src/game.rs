use std::io::Write;

use crate::cell::*;

pub struct Game {
    pub width: usize,
    pub height: usize,
    cells: Vec<Vec<Cell>>,
}

impl Game {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "Width and height must be greater than zero");
        let cells = vec![vec![Cell::Empty; width]; height];
        Game {
            width,
            height,
            cells,
        }
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Option<&Cell> {
        if x < self.width && y < self.height {
            Some(&self.cells[y][x])
        } else {
            None
        }
    }

    pub fn set_cell(&mut self, x: usize, y: usize, cell: Cell) -> Result<(), String> {
        if x < self.width && y < self.height {
            self.cells[y][x] = cell;
            Ok(())
        } else {
            Err("Coordinates out of bounds".to_string())
        }
    }

    pub fn display(&self) {
        for row in &self.cells {
            for cell in row {
                print!("{} ", cell);
            }
            print!("\n");
        }
        std::io::stdout().flush().unwrap();
    }

    pub fn update(&mut self) {
        let mut new_grid = self.cells.clone();

        // Process generators, then rotators, then movers
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.get_cell(x, y).unwrap_or(&Cell::Empty);
                if let Cell::Generator(direction) = cell {
                    // Generate a new cell in the direction of the generator
                    let (dx, dy) = direction.forward();
                    let (cx, cy) = direction.backward();
                    let from_x = (x as isize + cx) as usize;
                    let from_y = (y as isize + cy) as usize;
                    let to_x = (x as isize + dx) as usize;
                    let to_y = (y as isize + dy) as usize;
                    let mut tx = x as isize + dx;
                    let mut ty = y as isize + dy;
                    let mut chain = Vec::new();
                    let mut found_space = false;

                    while tx >= 0 && ty >= 0 && tx < self.width as isize && ty < self.height as isize {
                        let c = self.get_cell(tx as usize, ty as usize).unwrap_or(&Cell::Empty);
                        if c.is_empty() {
                            found_space = true;
                            break; // stop at first empty cell
                        }
                        chain.push((tx as usize, ty as usize));
                        tx += dx;
                        ty += dy;
                    }

                    // If we never found an empty space, don't push anything
                    if !found_space {
                        continue;
                    }

                    if chain.iter().any(|&(px, py)| {
                        let cell = self.get_cell(px, py).unwrap_or(&Cell::Empty);
                        matches!(cell, Cell::Immobile)
                    }) {
                        continue; // If any cell in the chain is immobile, skip moving
                    }
                    let from_exists = from_x < self.width && from_y < self.height;
                    let from_isnt_empty = from_exists && !self.get_cell(from_x, from_y).unwrap_or(&Cell::Empty).is_empty();
                    if from_isnt_empty {
                        for (px, py) in chain.iter().rev() {
                            if let Some(cell_to_move) = new_grid.get_mut(*py).and_then(|row| row.get_mut(*px)) {
                                let cell = *cell_to_move; // Store the cell to move
                                *cell_to_move = Cell::Empty; // Clear the current position
                                let new_pos_x = (*px as isize + dx) as usize;
                                let new_pos_y = (*py as isize + dy) as usize;
                                if new_pos_x < self.width && new_pos_y < self.height {
                                    if let Some(new_cell) = new_grid.get_mut(new_pos_y).and_then(|row| row.get_mut(new_pos_x)) {
                                        *new_cell = cell; // Move the cell to the new position
                                    }
                                }
                            }
                        }
                    }

                    if let Some(from_cell) = self.get_cell(from_x, from_y) {
                        if !from_cell.is_empty() && to_x < self.width && to_y < self.height {
                            if let Some(to_cell) = new_grid.get_mut(to_y).and_then(|row| row.get_mut(to_x)) {
                                *to_cell = from_cell.clone();
                            }
                        }
                    }
                }
                self.cells = new_grid.clone();
            }
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.get_cell(x, y).unwrap_or(&Cell::Empty);
                if let Cell::CWRotator = cell {
                    // Rotate adjacent cells clockwise
                    let adjacent_cells = [
                        ((x + 1) % self.width, y), // Right
                        ((x + self.width - 1) % self.width, y), // Left
                        (x, (y + self.height - 1) % self.height), // Up
                        (x, (y + 1) % self.height), // Down
                    ];
                    for (adj_x, adj_y) in adjacent_cells.iter() {
                        if let Some(adj_cell) = new_grid.get_mut(*adj_y).and_then(|row| row.get_mut(*adj_x)) {
                            *adj_cell = adj_cell.rotate_clockwise();
                        }
                    }
                } else if let Cell::CCWRotator = cell {
                    // Rotate adjacent cells counterclockwise
                    let adjacent_cells = [
                        ((x + 1) % self.width, y), // Right
                        ((x + self.width - 1) % self.width, y), // Left
                        (x, (y + self.height - 1) % self.height), // Up
                        (x, (y + 1) % self.height), // Down
                    ];
                    for (adj_x, adj_y) in adjacent_cells.iter() {
                        if let Some(adj_cell) = new_grid.get_mut(*adj_y).and_then(|row| row.get_mut(*adj_x)) {
                            *adj_cell = adj_cell.rotate_counterclockwise();
                        }
                    }
                }
            }
        }

        self.cells = new_grid.clone();

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.get_cell(x, y).unwrap_or(&Cell::Empty);
                if let Cell::Mover(direction) = cell {
                    let (dx, dy) = direction.forward();
                    let new_x = (x as isize + dx) as usize;
                    let new_y = (y as isize + dy) as usize;

                    // Step forward until we hit an empty cell or leave bounds
                    let mut tx = x as isize + dx;
                    let mut ty = y as isize + dy;
                    let mut chain = Vec::new();
                    let mut found_space = false;

                    while tx >= 0 && ty >= 0 && tx < self.width as isize && ty < self.height as isize {
                        let c = self.get_cell(tx as usize, ty as usize).unwrap_or(&Cell::Empty);
                        if c.is_empty() {
                            found_space = true;
                            break; // stop at first empty cell
                        }
                        chain.push((tx as usize, ty as usize));
                        tx += dx;
                        ty += dy;
                    }

                    // If we never found an empty space, don't push anything
                    if !found_space {
                        continue;
                    }

                    if chain.iter().any(|&(px, py)| {
                        let cell = self.get_cell(px, py).unwrap_or(&Cell::Empty);
                        matches!(cell, Cell::Immobile)
                    }) {
                        continue; // If any cell in the chain is immobile, skip moving
                    }
                    for (px, py) in chain.iter().rev() {
                        if let Some(cell_to_move) = new_grid.get_mut(*py).and_then(|row| row.get_mut(*px)) {
                            let cell = *cell_to_move; // Store the cell to move
                            *cell_to_move = Cell::Empty; // Clear the current position
                            let new_pos_x = (*px as isize + dx) as usize;
                            let new_pos_y = (*py as isize + dy) as usize;
                            if new_pos_x < self.width && new_pos_y < self.height {
                                if let Some(new_cell) = new_grid.get_mut(new_pos_y).and_then(|row| row.get_mut(new_pos_x)) {
                                    *new_cell = cell; // Move the cell to the new position
                                }
                            }
                        }
                    }

                    // Clear the original mover position
                    if let Some(original_cell) = new_grid.get_mut(y).and_then(|row| row.get_mut(x)) {
                        *original_cell = Cell::Empty; // Clear the original mover position
                    }

                    // Set the mover in the new position
                    if new_x < self.width && new_y < self.height {
                        if let Some(new_cell) = new_grid.get_mut(new_y as usize).and_then(|row| row.get_mut(new_x as usize)) {
                            *new_cell = Cell::Mover(*direction); // Set the mover in the new position
                        }
                    }
                }
            }
        }
        self.cells = new_grid;
    }
}
