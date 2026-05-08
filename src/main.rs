use macroquad::prelude::*;
use macroquad::audio::{load_sound, play_sound, Sound, PlaySoundParams};
use macroquad::rand;

const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 600.0;

const PADDLE_W: f32 = 20.0;
const PADDLE_H: f32 = 120.0;

const BALL_SIZE: f32 = 18.0;

const CYAN: Color = Color::new(0.0, 1.0, 1.0, 1.0);
const PINK: Color = Color::new(1.0, 0.0, 1.0, 1.0);
const GRAY: Color = Color::new(0.6, 0.6, 0.6, 1.0);

enum State {
    Menu,
    Game,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Ping Pong".to_string(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let hit_sound: Sound = load_sound("hit.wav").await.unwrap();
    let goal_sound: Sound = load_sound("goal.wav").await.unwrap();

    let mut state = State::Menu;

    let mut selected = 0;
    let mut bot_speed = 3.0;

    let mut player_y = HEIGHT / 2.0;
    let mut bot_y = HEIGHT / 2.0;

    let mut ball_x = WIDTH / 2.0;
    let mut ball_y = HEIGHT / 2.0;

    let mut ball_vx = 5.0;
    let mut ball_vy = 3.0;

    let mut player_score = 0;
    let mut bot_score = 0;

    let mut bot_target = HEIGHT / 2.0;
    let mut timer = 0.0;

    loop {
        clear_background(Color::from_rgba(10, 10, 20, 255));

        match state {
            State::Menu => {
                let diff = ["Easy", "Normal", "Hard"];

                if is_key_pressed(KeyCode::Up) && selected > 0 {
                    selected -= 1;
                }

                if is_key_pressed(KeyCode::Down) && selected < 2 {
                    selected += 1;
                }

                if is_key_pressed(KeyCode::Enter) {
                    bot_speed = match selected {
                        0 => 2.5,
                        1 => 4.0,
                        _ => 5.5,
                    };
                    state = State::Game;
                }

                draw_text("PING PONG", 340.0, 120.0, 70.0, WHITE);
                draw_text("Choose difficulty", 320.0, 200.0, 40.0, GRAY);

                for i in 0..3 {
                    let c = if i == selected { CYAN } else { WHITE };
                    draw_text(diff[i], 450.0, 300.0 + i as f32 * 60.0, 50.0, c);
                }
            }

            State::Game => {
                if is_key_down(KeyCode::Up) {
                    player_y -= 6.0;
                }
                if is_key_down(KeyCode::Down) {
                    player_y += 6.0;
                }

                player_y = player_y.clamp(0.0, HEIGHT - PADDLE_H);

                timer += get_frame_time();

                if timer > 0.12 {
                    bot_target = ball_y + rand::gen_range(-90.0, 90.0);
                    timer = 0.0;
                }

                if bot_y + PADDLE_H / 2.0 < bot_target {
                    bot_y += bot_speed;
                } else {
                    bot_y -= bot_speed;
                }

                bot_y = bot_y.clamp(0.0, HEIGHT - PADDLE_H);

                ball_x += ball_vx;
                ball_y += ball_vy;

                if ball_y <= BALL_SIZE || ball_y >= HEIGHT - BALL_SIZE {
                    ball_vy *= -1.0;
                    play_sound(&hit_sound, PlaySoundParams { looped: false, volume: 1.0 });
                }

                if ball_x < 0.0 {
                    bot_score += 1;
                    play_sound(&goal_sound, PlaySoundParams { looped: false, volume: 1.0 });
                    reset_ball(&mut ball_x, &mut ball_y, &mut ball_vx, &mut ball_vy, false);
                }

                if ball_x > WIDTH {
                    player_score += 1;
                    play_sound(&goal_sound, PlaySoundParams { looped: false, volume: 1.0 });
                    reset_ball(&mut ball_x, &mut ball_y, &mut ball_vx, &mut ball_vy, true);
                }

                if ball_x - BALL_SIZE <= 70.0
                    && ball_y >= player_y
                    && ball_y <= player_y + PADDLE_H
                {
                    ball_vx = ball_vx.abs();
                    play_sound(&hit_sound, PlaySoundParams { looped: false, volume: 1.0 });
                }

                if ball_x + BALL_SIZE >= WIDTH - 70.0
                    && ball_y >= bot_y
                    && ball_y <= bot_y + PADDLE_H
                {
                    if rand::gen_range(0, 100) > 20 {
                        ball_vx = -ball_vx.abs();
                        play_sound(&hit_sound, PlaySoundParams { looped: false, volume: 1.0 });
                    }
                }

                draw_rectangle(50.0, player_y, PADDLE_W, PADDLE_H, CYAN);
                draw_rectangle(WIDTH - 70.0, bot_y, PADDLE_W, PADDLE_H, PINK);

                draw_circle(ball_x, ball_y, BALL_SIZE, WHITE);

                draw_text(&player_score.to_string(), 450.0, 80.0, 60.0, CYAN);
                draw_text(&bot_score.to_string(), 550.0, 80.0, 60.0, PINK);
            }
        }

        next_frame().await;
    }
}

fn reset_ball(x: &mut f32, y: &mut f32, vx: &mut f32, vy: &mut f32, right: bool) {
    *x = WIDTH / 2.0;
    *y = HEIGHT / 2.0;
    *vx = if right { 5.0 } else { -5.0 };
    *vy = rand::gen_range(-3.0, 3.0);
}