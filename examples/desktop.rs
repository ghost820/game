use std::thread;
use std::time::{Duration, Instant};

use minifb::{Key, Window, WindowOptions};

use game::{self, Framebuffer, State};

const FRAME_TIME: f64 = 1.0 / 30.0;

const FRAMEBUFFER_WIDTH: usize = 1280;
const FRAMEBUFFER_HEIGHT: usize = 720;
const FRAMEBUFFER_BPP: usize = 4;
const FRAMEBUFFER_SIZE: usize = FRAMEBUFFER_WIDTH * FRAMEBUFFER_HEIGHT;

fn main() {
    game::logger::init(|args| std::print!("{}", args));

    let mut window = Window::new(
        "Game",
        FRAMEBUFFER_WIDTH,
        FRAMEBUFFER_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();

    window.set_target_fps(0);

    let mut buffer = vec![0u32; FRAMEBUFFER_SIZE];
    let mut game_state = State::default();

    let origin = Instant::now();

    game::profiling::calibrate(
        || origin.elapsed(),
        |deadline| {
            thread::sleep(deadline.saturating_sub(origin.elapsed()));
        },
    );

    let mut deadline = Instant::now();
    let frame_time = Duration::from_secs_f64(FRAME_TIME);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let game_buffer = Framebuffer::new(
            FRAMEBUFFER_WIDTH,
            FRAMEBUFFER_HEIGHT,
            FRAMEBUFFER_BPP,
            bytemuck::cast_slice_mut(&mut buffer),
        );

        game::update_and_render(&mut game_state, game_buffer, FRAME_TIME as f32);

        deadline += frame_time;
        if !sleep_until(deadline) {
            #[cfg(debug_assertions)]
            println!("Game: FPS drop");
        }

        window
            .update_with_buffer(&buffer, FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT)
            .unwrap();
    }
}

fn sleep_until(deadline: Instant) -> bool {
    let now = Instant::now();

    if now >= deadline {
        return false;
    }

    thread::sleep(deadline - now);
    true
}
