use macroquad::{input::KeyCode::{D, F, Q, S, W, A}, prelude::*, rand::gen_range, telemetry::frame};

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
    reinforced: bool,
}

struct Wall{
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    breakable: bool,
    hit: bool,
}

struct Bullet{
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    hit: bool,
}

pub async fn run_game() -> f32{
    let mut debug = false;

    let cube_texture = Texture2D::from_file_with_format(include_bytes!("assets/cube.png"), Some(ImageFormat::Png));
    let gun_texture = Texture2D::from_file_with_format(include_bytes!("assets/gun.png"), Some(ImageFormat::Png));

    let mut cube_height = 0.0;
    let mut cube_x = 0.0;
    let mut vertical_velocity = 0.0;
    let mut horizontal_velocity = 0.0;
    let mut on_ground = false;
    let mut p_spawn_timer = 2.0;
    let mut difficulty= 1.0;
    let mut next_score: i32 = 0;

    // GUN
    let mut gun_timer= 0.0;
    let mut gun_out = false;
    let mut ammo = 7;
    let mut ammo_recharge_timer = 7.0;

    let mut time_alive = 0.0;

    let mut bullets: Vec<Bullet> = Vec::new();

    let mut platforms: Vec<Platform> = Vec::new();
    let mut walls: Vec<Wall> = Vec::new();

    platforms.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (true) }); // low
    platforms.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) }); // low
    walls.push(Wall { x: (screen_width() + 150.0), y: (100.0 - PLATFORM_THICKNESS), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT - PLATFORM_THICKNESS), breakable: (false), hit: (false) });
    walls.push(Wall { x: (screen_width() + 150.0), y: (200.0 - PLATFORM_THICKNESS), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT - PLATFORM_THICKNESS), breakable: (true), hit: (false) });
    
    next_frame().await;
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

        // przyspieszanie / zatrzymanie
        if is_key_down(D){
            horizontal_velocity = ACCELERATION;
        }

        if is_key_down(A){
            horizontal_velocity = -PLATFORM_SPEED * difficulty;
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

        // GUN
        if (is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(F)) && ammo > 0{
            gun_out = true;
            bullets.push(Bullet { x: (CUBE_X_POS + cube_x + CUBE_SIZE), y: (screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height + 5.0), w: (20.0), h: (5.0), hit: (false) });
            gun_timer = 1.0;
            ammo -= 1;
        }

        if gun_timer <= 0.0{
            gun_out = false;
        }

        if ammo_recharge_timer <= 0.0{
            ammo += 1;
            ammo_recharge_timer = 7.0;
        }



        for b in bullets.iter_mut(){
            b.x += 2.0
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

            let ascending = vertical_velocity > 0.0;
            let hit_bottom = last_height + CUBE_SIZE < p.y - p.h;
            let idk = cube_height + CUBE_SIZE >= p.y - p.h;

            if !p.reinforced{
                if falling && overlaps_x && crossed_top && !fall{
                    cube_height = p.y;
                    vertical_velocity = 0.0;
                    on_ground = true;
                }
            } else {
                if ascending && overlaps_x && hit_bottom && idk{
                    cube_height = p.y - p.h - CUBE_SIZE;
                    vertical_velocity = 0.0;
                }
                if falling && overlaps_x && crossed_top{
                    cube_height = p.y;
                    vertical_velocity = 0.0;
                    on_ground = true;
                }
                let hit_side = cube_height < p.y && cube_height + CUBE_SIZE > p.y - p.h;
                if overlaps_x && hit_side{
                    cube_x = p.x - CUBE_X_POS - CUBE_SIZE;
                    horizontal_velocity = 0.0;

                    if cube_x < 0.0{
                        return time_alive;
                    }
                }



            }
        }

        for w in walls.iter_mut(){
            let overlaps_x = CUBE_X_POS + cube_x + CUBE_SIZE >= w.x && CUBE_X_POS + cube_x <= w.x + w.w;
            let overlaps_y = cube_height <= w.y && cube_height + CUBE_SIZE >= w.y - w.h;
            if overlaps_x && overlaps_y{
                return time_alive;
            }


            for b in bullets.iter_mut(){
                let b_overlaps_x = b.x <= w.x + w.w && b.x + b.w >= w.x;
                let b_overlaps_y = screen_height() - FLOOR_HEIGHT - b.y - b.h <= w.y && screen_height() - FLOOR_HEIGHT - b.y >= w.y - w.h;  
                if b_overlaps_x && b_overlaps_y{
                    if w.breakable{
                        w.hit = true;
                    }
                    b.hit = true;
                }
            }
        }
        walls.retain(|w| w.hit == false);
        bullets.retain(|b| b.hit == false && b.x < screen_width());

        let score: i32 = time_alive as i32;

        if score % 10 == 1 && next_score != score{
            difficulty += 0.5;
        }
        next_score = score;

        if gun_timer > 0.0{
            gun_timer -= dt;
        }

        if ammo < 7{
            ammo_recharge_timer -= dt;
        }

        p_spawn_timer -= dt * difficulty;
        time_alive += dt;

        clear_background(Color::from_rgba(255, 255, 255, 255));
        draw_rectangle(0.0,  screen_height() - FLOOR_HEIGHT, screen_width(), FLOOR_HEIGHT, GREEN); // floor

        for p in platforms.iter() {
            if p.reinforced{
                draw_rectangle(p.x, screen_height() - p.y - FLOOR_HEIGHT, p.w, p.h, PINK);
            } else {
                draw_rectangle(p.x, screen_height() - p.y - FLOOR_HEIGHT, p.w, p.h, BLUE);
            }
            
        }

        for w in walls.iter(){
            if w.breakable{
                draw_rectangle(w.x, screen_height() - w.y - FLOOR_HEIGHT, w.w, w.h, ORANGE);
            } else {
                draw_rectangle(w.x, screen_height() - w.y - FLOOR_HEIGHT, w.w, w.h, RED);
            }
            
        }

        for b in bullets.iter(){
            draw_rectangle(b.x, b.y, b.w, b.h, YELLOW);
        }


        //draw_rectangle(CUBE_X_POS + cube_x,  screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, CUBE_SIZE, CUBE_SIZE, RED); // cube
        draw_texture_ex(&cube_texture, CUBE_X_POS + cube_x, screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, WHITE, DrawTextureParams { dest_size: Some(vec2(CUBE_SIZE, CUBE_SIZE)), ..Default::default() } );

        if gun_out {
            draw_texture_ex(&gun_texture, CUBE_X_POS + cube_x + CUBE_SIZE, screen_height() - FLOOR_HEIGHT - CUBE_SIZE - cube_height, WHITE, DrawTextureParams { dest_size: Some(vec2(CUBE_SIZE, CUBE_SIZE)), ..Default::default() } );
        }

        
        draw_text("W - jump | D - accelerate | S - fall | Q for debug", 20.0, 50.0, 32.0, BLACK);
        draw_text(&format!("Pistol ammo = {}/7 | recharge: {}", ammo, ammo_recharge_timer), 20.0, 100.0, 32.0, BLACK);
        if debug == true{
            draw_text(&format!("on_ground = {} | speed = {}", on_ground, horizontal_velocity.abs()), 20.0, 150.0, 32.0, BLACK);

            draw_text(&format!("platforms: {} | walls: {}", platforms.len(), walls.len()), 20.0, 250.0, 32.0, BLACK);
            draw_text(&format!("gun timer: {} | gun_out: {} | bullets: {}", gun_timer, gun_out, bullets.len()), 20.0, 300.0, 32.0, BLACK);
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
    let p_type = gen_range(0, 9);

            match p_type{
                0 => {
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false)});
                    return 2.5
                }, // low
                1 => {
                    p.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    return 2.5
                }, // mid
                2 => {
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    return 2.5
                }, // high
                3 => {
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (true) });
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (true) });
                    return 2.5
                }, // low-high
                4 => {
                p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                w.push(Wall { x: (screen_width() + 150.0), y: (200.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT), breakable: (false), hit: (false) });
                return 5.0
                }, // low platform bottom wall
                5 => {
                    w.push(Wall { x: (screen_width()), y: (WALL_HEIGHT * 2.0), w: (PLATFORM_THICKNESS), h: (200.0), breakable: (false), hit: (false) });
                    return 2.0
                }, // medium wall
                6 => {
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    p.push(Platform { x: (screen_width()), y: (300.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    w.push(Wall { x: (screen_width()), y: (600.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT*3.0 + PLATFORM_THICKNESS), breakable: (false), hit: (false) });
                    w.push(Wall { x: (screen_width()), y: (100.0), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT), breakable: (false), hit: (false) });
                    return 2.5
                }, // flappy bird wall
                7 => {
                    p.push(Platform { x: (screen_width()), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    p.push(Platform { x: (screen_width() * 1.5 + 300.0), y: (200.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (false) });
                    w.push(Wall { x: (screen_width() + 300.0), y: (100.0), w: (screen_width()/2.0), h: (WALL_HEIGHT), breakable: false, hit: (false) });
                    return 8.0
                }, // funny wall
                8 => {
                    p.push(Platform { x: (screen_width()), y: (100.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (true) });
                    p.push(Platform { x: (screen_width()), y: (250.0), w: (300.0), h: (PLATFORM_THICKNESS), reinforced: (true) });
                    w.push(Wall { x: (screen_width()), y: (screen_height()), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT + 250.0), breakable: (false), hit: (false) });
                    w.push(Wall { x: (screen_width()), y: (100.0 - PLATFORM_THICKNESS), w: (PLATFORM_THICKNESS), h: (WALL_HEIGHT), breakable: (false), hit: (false) });
                    w.push(Wall { x: (screen_width() + 150.0), y: (250.0 - PLATFORM_THICKNESS), w: (PLATFORM_THICKNESS), h: (1.5 * WALL_HEIGHT - PLATFORM_THICKNESS), breakable: (true), hit: (false) });
                    return 2.5
                }
                _ => { return 0.0 },
            }
}