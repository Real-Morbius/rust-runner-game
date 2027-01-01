use macroquad::{input::KeyCode::{R}, prelude::*, rand::gen_range};

pub enum EndOptions {
    Restart,
    Menu,
}

pub async fn show(x: f32) -> EndOptions{
    let options = ["Restart", "Menu"];
    let mut selected: usize = 0;
    let mut last_mouse_pos = Vec2::from(mouse_position());
    let score = x;

    next_frame().await;
    loop{
        let width = screen_width();
        let height = screen_height();

        let end_button: Vec<Rect> = (0..options.len()).map(|i| Rect::new(width / 2.0 - 127.5, height / 2.0 + i as f32 * 80.0, 255.0, 60.0)).collect();

        if is_key_pressed(R){
            return EndOptions::Restart;
        }

        let mouse_pos = Vec2::from(mouse_position());
        for(i, button) in end_button.iter().enumerate(){
            if button.contains(mouse_pos){
                if mouse_pos != last_mouse_pos{
                    selected = i;
                }
                if is_mouse_button_pressed(MouseButton::Left){
                    return if i == 0 { EndOptions::Restart } else { EndOptions::Menu };
                }
            }
        }
        last_mouse_pos = mouse_pos;

        clear_background(Color::from_rgba(255, 255, 255, 255));
        let t = measure_text("Rip dog", None, 70, 1.0);
        draw_text("Rip dog", width / 2.0 - t.width / 2.0, height / 4.0, 70.0, BLACK);
        draw_text(&format!("Score: {}", score.round()), 20.0, 350.0, 32.0, BLACK);

        for (i, button) in end_button.iter().enumerate() {
            let active = i == selected;

            let color = if active {
                Color::from_rgba(80, 80, 140, 255)
            } else {
                Color::from_rgba(50, 50, 90, 255)
            };
            draw_rectangle(button.x, button.y, button.w, button.h, color);

            let d = measure_text(options[i], None, 40, 1.0);
            draw_text(options[i], button.x + button.w / 2.0 - d.width / 2.0, button.y + button.h / 2.0 + d.height / 2.0, 40.0, WHITE);
        }

        next_frame().await;
    }
}