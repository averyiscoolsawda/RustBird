#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
mod desktop;
mod draw;
mod sound;
#[cfg(windows)]
mod windows;

use draw::{MID, PIPE};

const W: usize = 288;
const H: usize = 512;
const FLOOR: i32 = 404;
const BIRD_X: i32 = 58;
const START_Y: f32 = 210.0;
const GAP: i32 = 106;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Ready,
    Flying,
    Over,
}

#[derive(Clone, Copy)]
struct Pipe {
    x: f32,
    top: i32,
    scored: bool,
}

#[derive(Clone, Copy)]
struct Game {
    mode: Mode,
    seed: u32,
    pipes: [Option<Pipe>; 3],
    bird_y: f32,
    velocity: f32,
    tilt: f32,
    wing_time: f32,
    score: u32,
    tick: u32,
}

impl Game {
    const fn new() -> Self {
        Self {
            mode: Mode::Ready,
            seed: 0x1234_5678,
            pipes: [None; 3],
            bird_y: START_Y,
            velocity: 0.0,
            tilt: 0.0,
            wing_time: 0.0,
            score: 0,
            tick: 0,
        }
    }

    fn spawn(&mut self, x: f32) {
        let slot = self.pipes.iter_mut().find(|p| p.is_none()).unwrap();
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *slot = Some(Pipe {
            x,
            top: 70 + (self.seed % 170) as i32,
            scored: false,
        });
    }

    fn step(&mut self, dt: f32, pressed: bool) -> bool {
        if self.mode != Mode::Over {
            self.tick = self
                .tick
                .wrapping_add(if self.mode == Mode::Ready { 2 } else { 1 });
        }
        if pressed {
            if self.mode != Mode::Flying {
                self.pipes.fill(None);
                self.spawn(W as f32 + 35.0);
                self.bird_y = START_Y;
                self.tilt = 0.0;
                self.score = 0;
                self.mode = Mode::Flying;
            }
            self.velocity = -205.0;
            self.wing_time = 0.0;
        } else if self.mode != Mode::Over {
            self.wing_time = (self.wing_time + dt) % 0.32;
        }
        if self.mode != Mode::Flying {
            return false;
        }
        self.velocity += 550.0 * dt;
        self.bird_y += self.velocity * dt;
        let target = if self.velocity < 0.0 {
            (self.velocity * 0.2).max(-26.0)
        } else {
            (self.velocity * 0.32).min(82.0)
        };
        let turn = 900.0 * dt;
        self.tilt += (target - self.tilt).clamp(-turn, turn);

        let bx1 = BIRD_X + 4;
        let bx2 = BIRD_X + MID.w as i32 - 4;
        let by1 = self.bird_y as i32 + 3;
        let by2 = self.bird_y as i32 + MID.h() - 3;
        if by1 < 0 || by2 >= FLOOR {
            self.mode = Mode::Over;
        }
        let mut point = false;
        let mut spawn = true;
        for slot in &mut self.pipes {
            let Some(p) = slot else { continue };
            p.x -= 105.0 * dt;
            let right = p.x + PIPE.w as f32;
            if right < 0.0 {
                *slot = None;
                continue;
            }
            if !p.scored && right < BIRD_X as f32 {
                p.scored = true;
                self.score += 1;
                point = true;
            }
            spawn &= p.x < 140.0;
            let px = p.x as i32;
            if bx2 > px && bx1 < px + PIPE.w as i32 && (by1 < p.top || by2 > p.top + GAP) {
                self.mode = Mode::Over;
            }
        }
        if spawn {
            self.spawn(W as f32);
        }
        point
    }

    fn wing(&self) -> &'static draw::Sprite {
        if self.tilt > 55.0 {
            &MID
        } else {
            [&draw::DOWN, &MID, &draw::UP, &MID][(self.wing_time / 0.08) as usize % 4]
        }
    }
}

fn main() {
    #[cfg(windows)]
    windows::run();
    #[cfg(not(windows))]
    desktop::run();
}
