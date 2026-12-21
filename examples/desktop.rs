use std::mem::MaybeUninit;
use std::thread;
use std::time::{Duration, Instant};

use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

use game::input::{ButtonState, Input};
use game::math::Vec2;
use game::memory::MemoryArena;
use game::{self, Framebuffer, State};

const FRAME_TIME: f64 = 1.0 / 30.0;

const HEAP_SIZE: usize = 1_000_000;

const FRAMEBUFFER_WIDTH: usize = 1280;
const FRAMEBUFFER_HEIGHT: usize = 720;

const BACKBUFFER_SIZE: usize = FRAMEBUFFER_WIDTH * FRAMEBUFFER_HEIGHT;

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

    let mut buffer = vec![0u32; BACKBUFFER_SIZE];

    let arena_size = HEAP_SIZE - size_of::<State>();
    let mut arena_memory = vec![MaybeUninit::uninit(); arena_size];
    let arena = MemoryArena::new(&mut arena_memory);

    let mut game_state = State::default();

    println!("Arena capacity: {} bytes", arena.remaining());

    let mut input = Input::default();

    let origin = Instant::now();

    game::profiling::calibrate(
        || origin.elapsed(),
        |deadline| {
            thread::sleep(deadline.saturating_sub(origin.elapsed()));
        },
    );

    let mut deadline = Instant::now();
    let frame_time = Duration::from_secs_f64(FRAME_TIME);

    while window.is_open() {
        let game_buffer = Framebuffer::new(FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT, &mut buffer);

        update_input(&window, &mut input, FRAME_TIME as f32);

        game::update_and_render(&mut game_state, &arena, game_buffer, &input);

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

fn update_input(window: &Window, input: &mut Input, dt: f32) {
    input.dt = dt;

    let controller = &mut input.controller;

    for (button, key) in [
        (&mut controller.w, Key::W),
        (&mut controller.a, Key::A),
        (&mut controller.s, Key::S),
        (&mut controller.d, Key::D),
        (&mut controller.q, Key::Q),
        (&mut controller.e, Key::E),
        (&mut controller.arrow_up, Key::Up),
        (&mut controller.arrow_left, Key::Left),
        (&mut controller.arrow_down, Key::Down),
        (&mut controller.arrow_right, Key::Right),
        (&mut controller.enter, Key::Enter),
        (&mut controller.escape, Key::Escape),
    ] {
        update_button(button, window.is_key_down(key));
    }

    if let Some((x, y)) = window.get_mouse_pos(MouseMode::Clamp) {
        input.mouse.position = Vec2::new(x, y);
    }

    update_button(
        &mut input.mouse.left,
        window.get_mouse_down(MouseButton::Left),
    );

    update_button(
        &mut input.mouse.right,
        window.get_mouse_down(MouseButton::Right),
    );
}

fn update_button(button: &mut ButtonState, down: bool) {
    button.half_transition_count = u32::from(button.ended_down != down);
    button.ended_down = down;
}
