use macroquad::{input::KeyCode::{Q, S}, prelude::*, rand::gen_range};

// Kocham rdzować po całym pokładzie argh

const FLOOR_HEIGHT: f32 = 40.0;
const CUBE_SIZE: f32 = 50.0;
const CUBE_X_POS: f32 = 40.0;
const GRAVITY: f32 = 1800.0;
const JUMP_FORCE: f32 = 900.0;
const ACCELERATION: f32 = 200.0;
const FRICTION: f32 = 100.0;
const PLATFORM_THICKNESS: f32 = 15.0;
const PLATFORM_SPEED: f32 = 150.0;

struct Platform{
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

pub async fn run_game() {
    let mut debug = false;

    let cube_texture = Texture2D::from_file_with_format(include_bytes!("assets/cube.png"), Some(ImageFormat::Png));

    let mut cube_height = 0.0;
    let mut cube_x = 0.0;
    let mut vertical_velocity = 0.0;
    let mut horizontal_velocity = 0.0;
    let mut on_ground = false;
    let mut p_spawn_timer = 0.0;

    let mut platforms: Vec<Platform> = Vec::new();
    platforms.push(Platform { x: (screen_width()), y: (100.0), w: (100.0), h: (PLATFORM_THICKNESS) }); // low

    

    loop {
        let dt = get_frame_time();

        if is_key_pressed(Q){
            if debug == false{
                debug = true
            } else {
                debug = false;
            }
        }

        
      // Skakanie
        if on_ground && is_mouse_button_pressed(MouseButton::Left){
            vertical_velocity = JUMP_FORCE;
        }

        if vertical_velocity > 0.0 && is_mouse_button_released(MouseButton::Left){
            vertical_velocity *= 0.45;
        }

        on_ground = false;
        let last_height= cube_height;
        vertical_velocity -= GRAVITY * dt;
        cube_height += vertical_velocity * dt;

        if cube_height < 0.0{
            cube_height = 0.0;
            vertical_velocity = 0.0;
            on_ground = true;
        }

        // przyspieszanie
        if is_mouse_button_down(MouseButton::Right){
            horizontal_velocity = ACCELERATION;
        }

        horizontal_velocity -= FRICTION * dt;
        cube_x += horizontal_velocity * dt;

        if is_mouse_button_released(MouseButton::Right){
            horizontal_velocity = 0.0;
        }

        if horizontal_velocity <= -125.0{
            horizontal_velocity = -125.0;
        }

        if cube_x < 0.0{
            cube_x = 0.0;
            horizontal_velocity = 0.0;
        }

        if cube_x > 690.0{
            horizontal_velocity = 0.0;
            cube_x = 690.0;
        }

        for p in platforms.iter_mut(){
            p.x -= PLATFORM_SPEED * dt;
        }

        platforms.retain(|p| p.x + p.w >= 0.0);

        if p_spawn_timer < 0.0{
            let p_type = gen_range(0, 4);

            match p_type{
                0 => platforms.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) }), // low
                1 => platforms.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS) }), // mid
                2 => platforms.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS) }), // high
                3 => {
                    platforms.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    platforms.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                }, // low-high
                _ => return,
            }
            p_spawn_timer = 2.5;
        }
        
        // fizyka na platformach
        for p in platforms.iter(){
            let falling = vertical_velocity <= 0.0;
            let overlaps_x = CUBE_X_POS + cube_x <= p.x + p.w && CUBE_X_POS + cube_x + CUBE_SIZE >= p.x;
            let crossed_top = last_height >= p.y && cube_height <= p.y;
            let fall = is_key_down(S);

            if falling && overlaps_x && crossed_top && !fall{
                cube_height = p.y;
                vertical_velocity = 0.0;
                on_ground = true;
            }
        }

        p_spawn_timer -= dt;

        clear_background(Color::from_rgba(255, 255, 255, 255));
        draw_rectangle(0.0,  screen_height() - FLOOR_HEIGHT, screen_width(), FLOOR_HEIGHT, GREEN); // floor

        for p in platforms.iter() {
            draw_rectangle(p.x, screen_height() - p.y - FLOOR_HEIGHT, p.w, p.h, BLUE);
        } 

        //draw_rectangle(CUBE_X_POS + cube_x,  screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, CUBE_SIZE, CUBE_SIZE, RED); // cube
        draw_texture_ex(&cube_texture, CUBE_X_POS + cube_x, screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, WHITE, DrawTextureParams { dest_size: Some(vec2(CUBE_SIZE, CUBE_SIZE)), ..Default::default() } );

        draw_text("LMB - jump | RMB - accelaeate | S - fall | Q for debug", 20.0, 100.0, 32.0, BLACK);
        if debug == true{
            draw_text(&format!("on_ground = {}", on_ground), 20.0, 150.0, 32.0, BLACK);
            draw_text(&format!("speed = {}", horizontal_velocity.abs()), 20.0, 200.0, 32.0, BLACK);
            draw_text(&format!("platforms: {}", platforms.len()), 20.0, 250.0, 32.0, BLACK);
            draw_text(&format!("to next platform: {}", p_spawn_timer), 20.0, 300.0, 32.0, BLACK);
        }

        next_frame().await;
    }
    
} 