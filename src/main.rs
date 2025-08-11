mod cell;
mod game;

fn main() {
    let mut game = game::Game::new(60, 40);
    game.set_cell(30, 20, cell::Cell::Generator(cell::Direction::Up)).unwrap();
    game.set_cell(31, 20, cell::Cell::Generator(cell::Direction::Right)).unwrap();
    game.set_cell(30, 21, cell::Cell::Generator(cell::Direction::Left)).unwrap();
    game.set_cell(31, 21, cell::Cell::Generator(cell::Direction::Down)).unwrap();
    game.set_cell(32, 21, cell::Cell::CWRotator).unwrap();
    loop {
        println!("\x1B[2J\x1B[1;1H");
        game.display();
        game.update();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
