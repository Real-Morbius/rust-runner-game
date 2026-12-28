use macroquad::prelude::*;
use macroquad::rand::gen_range;

const WYSOKOSC_PODLOGI: f32 = 50.0;
const ROZMIAR: f32 = 40.0;
const POZYCJA_X: f32 = 150.0;
const GRAWITACJA: f32 = 1800.0;
const SILA_SKOKU: f32 = 700.0;
const PREDKOSC_SWIATA: f32 = 300.0;
const PREDKOSC_OBROTU: f32 = 360.0; // stopnie na sekunde

struct Platforma {
    x: f32,
    szer: f32,
    wysokosc: f32,
    przepuszczona: bool,
}

fn na_platformie(wysokosc: f32, platformy: &[Platforma]) -> Option<usize> {
    platformy.iter().position(|p| {
        !p.przepuszczona
            && (wysokosc - p.wysokosc).abs() < 0.5
            && POZYCJA_X + ROZMIAR > p.x
            && POZYCJA_X < p.x + p.szer
    })
}

pub async fn uruchom_gre() {
    next_frame().await;

    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);

    let mut wysokosc = 0.0_f32;
    let mut predkosc_y = 0.0_f32;
    let mut przesuniecie = 0.0_f32;
    let mut platformy: Vec<Platforma> = Vec::new();
    let mut do_nastepnej = 1.5_f32;

    let mut kat = 0.0_f32;      // aktualny kat obrotu w stopniach
    let mut cel_kata = 0.0_f32; // kat, do ktorego kostka ma sie obrocic

    loop {
        let dt = get_frame_time();
        let szer = screen_width();
        let wys = screen_height();
        let y_podlogi = wys - WYSOKOSC_PODLOGI;

        // --- wejscie ---
        let stoi_na = na_platformie(wysokosc, &platformy);
        let na_podlozu = wysokosc <= 0.0 || stoi_na.is_some();

        let skok = is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up);
        let zeskok = is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down);

        if na_podlozu && skok {
            predkosc_y = SILA_SKOKU;
            cel_kata = kat + 90.0; // kolejny obrot o 90 stopni
        } else if zeskok {
            if let Some(i) = stoi_na {
                platformy[i].przepuszczona = true;
                predkosc_y = -200.0;
            }
        }

        // --- fizyka gracza ---
        let stara = wysokosc;
        predkosc_y -= GRAWITACJA * dt;
        wysokosc += predkosc_y * dt;

        if predkosc_y <= 0.0 {
            let mut ladowanie: Option<f32> = None;
            for p in platformy.iter() {
                let nad_platforma = POZYCJA_X + ROZMIAR > p.x && POZYCJA_X < p.x + p.szer;
                if !p.przepuszczona
                    && nad_platforma
                    && stara >= p.wysokosc - 0.01
                    && wysokosc <= p.wysokosc
                {
                    ladowanie = Some(ladowanie.map_or(p.wysokosc, |h| h.max(p.wysokosc)));
                }
            }
            if let Some(h) = ladowanie {
                wysokosc = h;
                predkosc_y = 0.0;
            }
        }

        if wysokosc <= 0.0 {
            wysokosc = 0.0;
            predkosc_y = 0.0;
        }

        // --- obrot kostki ---
        let ladnie_stoi = wysokosc <= 0.0 || na_platformie(wysokosc, &platformy).is_some();
        if ladnie_stoi {
            // po wylądowaniu kostka leży równo (obrot domkniety do 90 stopni)
            kat = cel_kata % 360.0;
            cel_kata = kat;
        } else if kat < cel_kata {
            kat = (kat + PREDKOSC_OBROTU * dt).min(cel_kata);
        }

        // --- platformy ---
        for p in platformy.iter_mut() {
            p.x -= PREDKOSC_SWIATA * dt;
            if p.przepuszczona && wysokosc < p.wysokosc - 1.0 {
                p.przepuszczona = false;
            }
        }
        platformy.retain(|p| p.x + p.szer > 0.0);

        do_nastepnej -= dt;
        if do_nastepnej <= 0.0 {
            platformy.push(Platforma {
                x: szer,
                szer: gen_range(150.0, 300.0),
                wysokosc: gen_range(70.0, 100.0),
                przepuszczona: false,
            });
            do_nastepnej = gen_range(1.0, 2.0);
        }

        // --- ruch podlogi ---
        przesuniecie = (przesuniecie + PREDKOSC_SWIATA * dt) % 80.0;

        // --- rysowanie ---
        clear_background(Color::from_rgba(30, 30, 50, 255));

        draw_rectangle(0.0, y_podlogi, szer, WYSOKOSC_PODLOGI, Color::from_rgba(60, 60, 90, 255));
        draw_line(0.0, y_podlogi, szer, y_podlogi, 3.0, GRAY);

        let ile = (szer / 80.0) as i32 + 2;
        for i in 0..ile {
            let x = i as f32 * 80.0 - przesuniecie;
            draw_rectangle(x, y_podlogi + 40.0, 40.0, 6.0, GRAY);
        }

        for p in platformy.iter() {
            let y = y_podlogi - p.wysokosc;
            draw_rectangle(p.x, y, p.szer, 15.0, Color::from_rgba(100, 100, 150, 255));
            draw_line(p.x, y, p.x + p.szer, y, 3.0, GRAY);
        }

        // obracany czerwony szescian (rysowany wzgledem srodka)
        let srodek_x = POZYCJA_X + ROZMIAR / 2.0;
        let srodek_y = y_podlogi - wysokosc - ROZMIAR / 2.0;
        draw_rectangle_ex(
            srodek_x,
            srodek_y,
            ROZMIAR,
            ROZMIAR,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: kat.to_radians(),
                color: RED,
            },
        );

        next_frame().await;
    }
}