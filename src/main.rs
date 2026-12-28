mod game;
mod menu;

use macroquad::prelude::Conf;
use menu::{show_menu, MenuOption};

fn konfiguracja() -> Conf {
    Conf {
        window_title: "Endless Runner".to_owned(),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(konfiguracja)]
async fn main() {
    match show_menu().await {
        MenuOption::Exit => return,
        MenuOption::Start => game::run_game().await,
    }
}