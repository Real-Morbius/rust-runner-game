use macroquad::{input::KeyCode::{D, Q, S, W}, prelude::*, rand::gen_range};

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
const WALL_HEIGHT: f32 = 100.0;

struct Platform{
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

struct Wall{
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

pub async fn run_game() -> f32{
    let mut debug = false;

    let cube_texture = Texture2D::from_file_with_format(include_bytes!("assets/cube.png"), Some(ImageFormat::Png));

    let mut cube_height = 0.0;
    let mut cube_x = 0.0;
    let mut vertical_velocity = 0.0;
    let mut horizontal_velocity = 0.0;
    let mut on_ground = false;
    let mut p_spawn_timer = 2.0;
    let mut difficulty= 1.0;
    let mut next_score: i32 = 0;
    
    let mut time_alive = 0.0;

    let mut platforms: Vec<Platform> = Vec::new();
    let mut walls: Vec<Wall> = Vec::new();
    platforms.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) }); // low
    walls.push(Wall { x: (screen_width() + 150.0), y: (100.0 - PLATFORM_THICKNESS), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT) });
    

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
        if on_ground && is_key_pressed(W){
            vertical_velocity = JUMP_FORCE;
        }

        if vertical_velocity > 0.0 && is_key_released(W){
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
        if is_key_down(D){
            horizontal_velocity = ACCELERATION;
        }

        horizontal_velocity -= FRICTION * dt;
        cube_x += horizontal_velocity * dt;

        if is_key_released(D){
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
            p.x -= PLATFORM_SPEED * dt * difficulty;
        }

        for w in walls.iter_mut(){
            w.x -= PLATFORM_SPEED * dt * difficulty;
        }

        platforms.retain(|p| p.x + p.w >= 0.0);
        walls.retain(|w| w.x + w.w >= 0.0);

        // platform spawning
        if p_spawn_timer < 0.0{
            p_spawn_timer = spawn_tile(&mut platforms, &mut walls);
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

        for w in walls.iter(){
            let overlaps_x = CUBE_X_POS + cube_x + CUBE_SIZE >= w.x && CUBE_X_POS + cube_x <= w.x + w.w;
            let overlaps_y = cube_height <= w.y && cube_height + CUBE_SIZE >= w.y - w.h;
            if overlaps_x && overlaps_y{
                return time_alive;
            }
        }

        let score: i32 = time_alive as i32;

        if score % 10 == 1 && next_score != score{
            difficulty += 0.5;
        }
        next_score = score;


        p_spawn_timer -= dt * difficulty;
        time_alive += dt;

        clear_background(Color::from_rgba(255, 255, 255, 255));
        draw_rectangle(0.0,  screen_height() - FLOOR_HEIGHT, screen_width(), FLOOR_HEIGHT, GREEN); // floor

        for p in platforms.iter() {
            draw_rectangle(p.x, screen_height() - p.y - FLOOR_HEIGHT, p.w, p.h, BLUE);
        }

        for w in walls.iter(){
            draw_rectangle(w.x, screen_height() - w.y - FLOOR_HEIGHT, w.w, w.h, RED);
        }

        //draw_rectangle(CUBE_X_POS + cube_x,  screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, CUBE_SIZE, CUBE_SIZE, RED); // cube
        draw_texture_ex(&cube_texture, CUBE_X_POS + cube_x, screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, WHITE, DrawTextureParams { dest_size: Some(vec2(CUBE_SIZE, CUBE_SIZE)), ..Default::default() } );

        draw_text("W - jump | D - accelerate | S - fall | Q for debug", 20.0, 100.0, 32.0, BLACK);
        if debug == true{
            draw_text(&format!("on_ground = {}", on_ground), 20.0, 150.0, 32.0, BLACK);
            draw_text(&format!("speed = {}", horizontal_velocity.abs()), 20.0, 200.0, 32.0, BLACK);
            draw_text(&format!("platforms: {}", platforms.len()), 20.0, 250.0, 32.0, BLACK);
            draw_text(&format!("walls: {}", walls.len()), 20.0, 300.0, 32.0, BLACK);
            draw_text(&format!("to next platform: {}", p_spawn_timer), 20.0, 350.0, 32.0, BLACK);
            draw_text(&format!("difficulty: {}", difficulty), 20.0, 400.0, 32.0, BLACK);
        } else {
             draw_text(&format!("score = {}", time_alive.round()), 20.0, 150.0, 32.0, BLACK);
        }

        next_frame().await;
    }
    
} 

// tile types
fn spawn_tile(p: &mut Vec<Platform>, w: &mut Vec<Wall>) -> f32{
    let p_type = gen_range(0, 8);

            match p_type{
                0 => {
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    return 2.5
                }, // low
                1 => {
                    p.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    return 2.5
                }, // mid
                2 => {
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    return 2.5
                }, // high
                3 => {
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    return 2.5
                }, // low-high
                4 => {
                p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                w.push(Wall { x: (screen_width() + 150.0), y: (200.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT) });
                return 5.0
                }, // low platform bottom wall
                5 => {
                    w.push(Wall { x: (screen_width()), y: (WALL_HEIGHT * 2.0), w: (PLATFORM_THICKNESS), h: (200.0) });
                    return 2.0
                }, // medium wall
                6 => {
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    w.push(Wall { x: (screen_width()), y: (600.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT*3.0 + PLATFORM_THICKNESS) });
                    w.push(Wall { x: (screen_width()), y: (100.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT) });
                    return 2.5
                } // flappy bird wall
                7 => {
                    p.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    p.push(Platform { x: (screen_width() * 1.5 + 300.0), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS) });
                    w.push(Wall { x: (screen_width() + 300.0), y: (100.0), w: (screen_width()/2.0), h: (WALL_HEIGHT) });
                    return 8.0
                }, // funny wall
                _ => { return 0.0 },
            }
}