use crate::{draw, sound, Game, Mode, H, W};
use minifb::{Key, MouseButton, Scale, Window, WindowOptions};
use std::time::Instant;

pub fn run() {
    let mut window = Window::new(
        "RustBird",
        W,
        H,
        WindowOptions {
            scale: Scale::X2,
            ..WindowOptions::default()
        },
    )
    .unwrap();
    #[cfg(target_os = "linux")]
    {
        let bird = &draw::MID;
        let mut icon = vec![bird.w as u64, bird.h() as u64];
        for y in 0..bird.h() {
            icon.extend(bird.row(y as usize).iter().map(|&pixel| pixel as u64));
        }
        window.set_icon(minifb::Icon::Buffer(icon.as_ptr(), icon.len() as u32));
    }
    let ding = sound::score_chime();
    let mut game = Game::new();
    let mut frame = vec![0; W * H];
    draw::render(&game, draw::FULL, W as i32, &mut frame);
    let mut last = Instant::now();
    let mut previous = (false, false);
    window.set_target_fps(30);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;
        let space = window.is_key_down(Key::Space);
        let mouse = window.get_mouse_down(MouseButton::Left);
        let pressed = (space && !previous.0) || (mouse && !previous.1);
        previous = (space, mouse);
        let old = game;
        if game.step(dt, pressed) {
            ding();
        }
        if game.mode != old.mode {
            window.set_target_fps(if game.mode == Mode::Flying { 60 } else { 30 });
        }
        draw::changes(&old, &game, |area| {
            let offset = area.y as usize * W + area.x as usize;
            draw::render(&game, area, W as i32, &mut frame[offset..]);
        });
        window.update_with_buffer(&frame, W, H).unwrap();
    }
}
