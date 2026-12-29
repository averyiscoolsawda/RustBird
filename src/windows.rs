use crate::{
    draw::{self, Rect, FULL},
    sound, Game, Mode, H, W,
};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HDC, HWND, RECT};
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::wingdi::{StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, SRCCOPY};
use winapi::um::winuser::*;

const SCALE: i32 = 2;
const PIXELS: usize = W * 48;

struct Screen {
    game: Game,
    scratch: Vec<u32>,
}

thread_local! {
    static SCREEN: RefCell<Screen> = RefCell::new(Screen {
        game: Game::new(),
        scratch: vec![0; PIXELS],
    });
}

impl Screen {
    fn paint(&mut self, dc: HDC, mut area: Rect) {
        let mut info: BITMAPINFO = unsafe { zeroed() };
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biWidth = area.w;
        while area.h > 0 {
            let h = area.h.min(PIXELS as i32 / area.w);
            info.bmiHeader.biHeight = -h;
            draw::render(&self.game, Rect { h, ..area }, area.w, &mut self.scratch);
            unsafe {
                StretchDIBits(
                    dc,
                    area.x * SCALE,
                    area.y * SCALE,
                    area.w * SCALE,
                    h * SCALE,
                    0,
                    0,
                    area.w,
                    h,
                    self.scratch.as_ptr().cast(),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
            }
            area.h -= h;
            area.y += h;
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            SCREEN.with_borrow_mut(|screen| screen.paint(dc, FULL));
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

fn open() -> HWND {
    let name: Vec<_> = "RustBird\0".encode_utf16().collect();
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: LoadIconW(instance, MAKEINTRESOURCEW(1)),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: name.as_ptr(),
            ..zeroed()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut bounds = RECT {
            left: 0,
            top: 0,
            right: W as i32 * SCALE,
            bottom: H as i32 * SCALE,
        };
        AdjustWindowRect(&mut bounds, style, 0);
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        assert!(!hwnd.is_null());
        ShowWindow(hwnd, SW_SHOWNORMAL);
        hwnd
    }
}

pub fn run() {
    let hwnd = open();
    let ding = sound::score_chime();
    let mut game = Game::new();
    let mut last = Instant::now();
    let mut next = last;
    loop {
        let mut pressed = false;
        unsafe {
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                match msg.message {
                    WM_QUIT => return,
                    WM_KEYDOWN if msg.wParam == VK_ESCAPE as usize => return,
                    WM_KEYDOWN if msg.wParam == VK_SPACE as usize => {
                        pressed |= msg.lParam & (1 << 30) == 0
                    }
                    WM_LBUTTONDOWN => pressed = true,
                    _ => {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            if IsIconic(hwnd) != 0 || (game.mode == Mode::Over && !pressed) {
                WaitMessage();
                next = Instant::now();
                last = next;
                continue;
            }
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;
        if game.step(dt, pressed) {
            ding();
        }
        unsafe {
            let dc = GetDC(hwnd);
            SCREEN.with_borrow_mut(|screen| {
                let old = screen.game;
                screen.game = game;
                draw::changes(&old, &game, |area| screen.paint(dc, area));
            });
            ReleaseDC(hwnd, dc);
        }
        let interval = Duration::from_secs_f64(if game.mode == Mode::Ready {
            1.0 / 30.0
        } else {
            1.0 / 60.0
        });
        next += interval;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            next = now;
        }
    }
}
