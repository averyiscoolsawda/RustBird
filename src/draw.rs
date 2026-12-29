use crate::{Game, Mode, BIRD_X, FLOOR, GAP, H, W};

const BIRD_RADIUS: i32 = 21;

struct Label {
    w: usize,
    rows: &'static [(u16, u16)],
    runs: &'static [(u8, u8, u8)],
    colors: &'static [u32],
}

impl Label {
    fn h(&self) -> i32 {
        self.rows.len() as i32
    }
}

pub struct Sprite {
    pub w: usize,
    rows: &'static [u16],
    pixels: &'static [u32],
}

include!(concat!(env!("OUT_DIR"), "/sprites.rs"));

impl Sprite {
    pub fn h(&self) -> i32 {
        self.rows.len() as i32
    }

    pub fn row(&self, y: usize) -> &[u32] {
        let start = self.rows[y] as usize;
        &self.pixels[start..start + self.w]
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const FULL: Rect = Rect {
    x: 0,
    y: 0,
    w: W as i32,
    h: H as i32,
};

impl Rect {
    fn intersect(self, other: Self) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let w = (self.x + self.w).min(other.x + other.w) - x;
        let h = (self.y + self.h).min(other.y + other.h) - y;
        (w > 0 && h > 0).then_some(Self { x, y, w, h })
    }
}

pub fn changes(old: &Game, new: &Game, mut paint: impl FnMut(Rect)) {
    if old.mode != new.mode {
        paint(FULL);
        return;
    }
    if new.mode == Mode::Over {
        return;
    }
    if old.tick / 2 != new.tick / 2 {
        paint(Rect {
            x: 0,
            y: FLOOR,
            w: W as i32,
            h: SCROLL_HEIGHT,
        });
    }
    if new.mode == Mode::Ready {
        if !std::ptr::eq(old.wing(), new.wing()) {
            paint(Rect {
                x: BIRD_X,
                y: new.bird_y as i32,
                w: MID.w as i32,
                h: MID.h(),
            });
        }
        return;
    }
    let y1 = old.bird_y as i32;
    let y2 = new.bird_y as i32;
    let radius = BIRD_RADIUS;
    let bird = Rect {
        x: BIRD_X + MID.w as i32 / 2 - radius,
        y: y1.min(y2) + MID.h() / 2 - radius,
        w: radius * 2,
        h: radius * 2 + (y2 - y1).abs(),
    };
    if let Some(area) = bird.intersect(FULL) {
        paint(area);
    }
    for (before, after) in old.pipes.iter().zip(new.pipes) {
        if let Some(p) = before {
            let x = after.map_or(-(PIPE.w as i32), |next| next.x as i32);
            let strip = Rect {
                x,
                y: 0,
                w: p.x as i32 + PIPE.w as i32 - x,
                h: FLOOR,
            };
            if let Some(area) = strip.intersect(FULL) {
                paint(Rect { h: p.top, ..area });
                let y = p.top + GAP;
                paint(Rect {
                    y,
                    h: FLOOR - y,
                    ..area
                });
            }
        }
    }
    if old.score != new.score {
        paint(Rect {
            x: 0,
            y: 35,
            w: W as i32,
            h: DIGIT_0.h(),
        });
    }
}

struct Canvas<'a> {
    area: Rect,
    stride: i32,
    pixels: &'a mut [u32],
}

impl Canvas<'_> {
    fn backdrop(&mut self, scroll: usize) {
        let x = self.area.x as usize;
        let w = self.area.w as usize;
        for (dy, row) in self.pixels.chunks_mut(self.stride as usize).enumerate() {
            let y = self.area.y as usize + dy;
            let source = if y < FLOOR as usize {
                &BACKGROUND.row(y)[x..]
            } else {
                &BASE.row(y - FLOOR as usize)[x + scroll..]
            };
            row[..w].copy_from_slice(&source[..w]);
        }
    }

    fn pipe(&mut self, x: i32, y: i32, flip: bool) {
        let bounds = Rect {
            x,
            y,
            w: PIPE.w as i32,
            h: PIPE.h(),
        };
        let Some(r) = self.area.intersect(bounds) else {
            return;
        };
        for dy in r.y..r.y + r.h {
            let sy = if flip {
                PIPE.h() - 1 - (dy - y)
            } else {
                dy - y
            } as usize;
            let (left, right) = PIPE_EDGES[sy];
            let start = (r.x - x).max(left as i32);
            let end = (r.x + r.w - x).min(right as i32);
            if start < end {
                let dst = ((dy - self.area.y) * self.stride + (x + start - self.area.x)) as usize;
                let src = &PIPE.row(sy)[start as usize..end as usize];
                self.pixels[dst..dst + src.len()].copy_from_slice(src);
            }
        }
    }

    fn label(&mut self, label: &Label, x: i32, y: i32) {
        let bounds = Rect {
            x,
            y,
            w: label.w as i32,
            h: label.h(),
        };
        let Some(r) = self.area.intersect(bounds) else {
            return;
        };
        for dy in r.y..r.y + r.h {
            let (start, end) = label.rows[(dy - y) as usize];
            let row = (dy - self.area.y) * self.stride;
            for &(left, right, index) in &label.runs[start as usize..end as usize] {
                let x1 = r.x.max(x + left as i32);
                let x2 = (r.x + r.w).min(x + right as i32);
                if x1 < x2 {
                    let dst = (row + x1 - self.area.x) as usize;
                    self.pixels[dst..dst + (x2 - x1) as usize].fill(label.colors[index as usize]);
                }
            }
        }
    }

    fn centered(&mut self, label: &Label, y: i32) {
        self.label(label, (W - label.w) as i32 / 2, y);
    }

    fn bird(&mut self, game: &Game) {
        let sprite = game.wing();
        let y = game.bird_y as i32;
        let hw = sprite.w as f32 * 0.5;
        let hh = sprite.h() as f32 * 0.5;
        let cx = BIRD_X + hw as i32;
        let cy = y + hh as i32;
        let Some(r) = self.area.intersect(Rect {
            x: cx - BIRD_RADIUS,
            y: cy - BIRD_RADIUS,
            w: BIRD_RADIUS * 2,
            h: BIRD_RADIUS * 2,
        }) else {
            return;
        };
        let (sin, cos) = game.tilt.to_radians().sin_cos();
        for dy in r.y..(r.y + r.h).min(FLOOR) {
            let v = (dy - cy) as f32 + 0.5;
            let dst = ((dy - self.area.y) * self.stride + (r.x - self.area.x)) as usize;
            for (i, p) in self.pixels[dst..dst + r.w as usize].iter_mut().enumerate() {
                let u = (r.x + i as i32 - cx) as f32 + 0.5;
                let sx = hw + u * cos + v * sin;
                let sy = hh - u * sin + v * cos;
                if (0.0..sprite.w as f32).contains(&sx) && (0.0..sprite.h() as f32).contains(&sy) {
                    let color = sprite.row(sy as usize)[sx as usize];
                    if color != 0 {
                        *p = color;
                    }
                }
            }
        }
    }

    fn score(&mut self, mut value: u32) {
        const DIGITS: [&Label; 10] = [
            &DIGIT_0, &DIGIT_1, &DIGIT_2, &DIGIT_3, &DIGIT_4, &DIGIT_5, &DIGIT_6, &DIGIT_7,
            &DIGIT_8, &DIGIT_9,
        ];
        let mut digits = [0usize; 10];
        let mut count = 0;
        let mut width = 0;
        loop {
            let digit = (value % 10) as usize;
            digits[count] = digit;
            width += DIGITS[digit].w;
            count += 1;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        let mut x = ((W - width) / 2) as i32;
        for &d in digits[..count].iter().rev() {
            self.label(DIGITS[d], x, 35);
            x += DIGITS[d].w as i32;
        }
    }
}

pub fn render(game: &Game, area: Rect, stride: i32, pixels: &mut [u32]) {
    let len = ((area.h - 1) * stride + area.w) as usize;
    let mut canvas = Canvas {
        area,
        stride,
        pixels: &mut pixels[..len],
    };
    canvas.backdrop((game.tick / 2 % 48) as usize);
    if area.y >= FLOOR {
        return;
    }
    canvas.area.h = area.h.min(FLOOR - area.y);
    for pipe in game.pipes.iter().flatten() {
        let x = pipe.x as i32;
        canvas.pipe(x, pipe.top - PIPE.h(), true);
        canvas.pipe(x, pipe.top + GAP, false);
    }
    canvas.bird(game);
    if game.mode == Mode::Ready {
        canvas.centered(&TITLE, 48);
        canvas.centered(&READY, 132);
    } else {
        if game.mode == Mode::Over {
            canvas.centered(&GAME_OVER, 100);
        }
        if area.y < 35 + DIGIT_0.h() && area.y + area.h > 35 {
            canvas.score(game.score);
        }
    }
}
