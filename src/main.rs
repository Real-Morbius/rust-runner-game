mod game;
mod menu;
mod gameover;

use macroquad::prelude::Conf;
use menu::{show_menu, MenuOption};
use gameover::{show, EndOptions};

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
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    loop{
        match show_menu().await {
        MenuOption::Exit => return,
        MenuOption::Start => {
            loop{
                let score = game::run_game().await;
                match show(score).await {
                    EndOptions::Menu => break,
                    EndOptions::Restart => continue,
                }
            }
        }
    }
}
}