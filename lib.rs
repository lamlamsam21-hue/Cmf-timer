#![no_std]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// ---------------------------------------------------------------------------
// CMF Watch Pro 2 Display & Hardware Constants (466x466 Round AMOLED)
// ---------------------------------------------------------------------------
const SCREEN_W: i32 = 466;
const SCREEN_H: i32 = 466;
const CENTER_X: i32 = 233;
const CENTER_Y: i32 = 233;

// Nothing / CMF Signature Palette (RGB565)
const COLOR_BG: u16 = 0x0000;        // Pure Black (AMOLED)
const COLOR_SURFACE: u16 = 0x18E3;   // Dark Charcoal (#1C1C1C)
const COLOR_TEXT: u16 = 0xFFFF;      // Pure White
const COLOR_MUTED: u16 = 0x8410;     // Dot-matrix Grey
const COLOR_ACCENT: u16 = 0xF800;    // CMF Signature Red/Orange (#FF2A00)

#[derive(Copy, Clone, PartialEq)]
enum ScreenMode {
    Launcher,
    QuickTimer,
    MiniCalendar,
}

#[derive(Copy, Clone)]
pub struct AppState {
    mode: ScreenMode,
    selected_index: u8,     // 0 = Timer, 1 = Calendar
    timer_seconds: u32,     // Countdown value in seconds
    timer_running: bool,
    cal_month_offset: i8,   // 0 = Current month, +/- via crown
}

impl AppState {
    pub const fn new() -> Self {
        Self {
            mode: ScreenMode::Launcher,
            selected_index: 0,
            timer_seconds: 300, // Default 5 min (300s)
            timer_running: false,
            cal_month_offset: 0,
        }
    }

    /// Handle rotating digital crown delta (+1 clockwise, -1 counter-clockwise)
    pub fn on_crown(&mut self, delta: i32) {
        match self.mode {
            ScreenMode::Launcher => {
                if delta != 0 {
                    self.selected_index = (self.selected_index + 1) % 2;
                }
            }
            ScreenMode::QuickTimer => {
                if !self.timer_running {
                    // Adjust by 1 minute (60s) per crown tick, clamped 1m..99m
                    let step = delta * 60;
                    let next = (self.timer_seconds as i32 + step).clamp(60, 5940);
                    self.timer_seconds = next as u32;
                }
            }
            ScreenMode::MiniCalendar => {
                let next = (self.cal_month_offset as i32 + delta).clamp(-12, 12);
                self.cal_month_offset = next as i8;
            }
        }
    }

    /// Handle screen tap (x, y in 0..466)
    pub fn on_tap(&mut self, _x: i32, y: i32) {
        match self.mode {
            ScreenMode::Launcher => {
                if y < CENTER_Y {
                    self.mode = ScreenMode::QuickTimer;
                } else {
                    self.mode = ScreenMode::MiniCalendar;
                }
            }
            ScreenMode::QuickTimer => {
                if y > 330 {
                    // Bottom pill button -> Back to Launcher
                    self.mode = ScreenMode::Launcher;
                } else {
                    // Center dial tap -> Start / Pause timer
                    self.timer_running = !self.timer_running;
                }
            }
            ScreenMode::MiniCalendar => {
                if y > 360 {
                    self.mode = ScreenMode::Launcher;
                }
            }
        }
    }

    /// Handle physical crown button press (Back / Confirm)
    pub fn on_button_press(&mut self) {
        match self.mode {
            ScreenMode::Launcher => {
                self.mode = if self.selected_index == 0 {
                    ScreenMode::QuickTimer
                } else {
                    ScreenMode::MiniCalendar
                };
            }
            ScreenMode::QuickTimer | ScreenMode::MiniCalendar => {
                self.mode = ScreenMode::Launcher;
            }
        }
    }

    /// Called once per second by firmware RTC tick
    pub fn on_tick_1s(&mut self) {
        if self.timer_running && self.timer_seconds > 0 {
            self.timer_seconds -= 1;
            if self.timer_seconds == 0 {
                self.timer_running = false;
                // Trigger speaker chime + haptic motor via FMC SDK hook
                unsafe { wp2_vibrate_and_chime(); }
            }
        }
    }
}

static mut STATE: AppState = AppState::new();

// ---------------------------------------------------------------------------
// C-ABI Entry Points Expected by FMC Tools .wp2app Loader
// ---------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn app_init() {
    unsafe {
        STATE = AppState::new();
    }
}

#[no_mangle]
pub extern "C" fn app_on_crown(delta: i32) {
    unsafe {
        STATE.on_crown(delta);
    }
}

#[no_mangle]
pub extern "C" fn app_on_touch(x: i32, y: i32) {
    unsafe {
        STATE.on_tap(x, y);
    }
}

#[no_mangle]
pub extern "C" fn app_on_key() {
    unsafe {
        STATE.on_button_press();
    }
}

#[no_mangle]
pub extern "C" fn app_on_tick() {
    unsafe {
        STATE.on_tick_1s();
    }
}

#[no_mangle]
pub extern "C" fn app_render(fb: *mut u16) {
    if fb.is_null() {
        return;
    }
    let buffer = unsafe { core::slice::from_raw_parts_mut(fb, (SCREEN_W * SCREEN_H) as usize) };
    // Clear AMOLED background
    buffer.fill(COLOR_BG);

    let state = unsafe { STATE };
    match state.mode {
        ScreenMode::Launcher => render_launcher(buffer, state.selected_index),
        ScreenMode::QuickTimer => render_timer(buffer, state.timer_seconds, state.timer_running),
        ScreenMode::MiniCalendar => render_calendar(buffer, state.cal_month_offset),
    }
}

// ---------------------------------------------------------------------------
// Minimalist Dot-Matrix / Geometric Framebuffer Primitives
// ---------------------------------------------------------------------------
fn fill_rect(buf: &mut [u16], x0: i32, y0: i32, w: i32, h: i32, color: u16) {
    for y in y0.max(0)..(y0 + h).min(SCREEN_H) {
        let row = (y * SCREEN_W) as usize;
        for x in x0.max(0)..(x0 + w).min(SCREEN_W) {
            buf[row + x as usize] = color;
        }
    }
}

fn render_launcher(buf: &mut [u16], selected: u8) {
    // Top card: TIMER
    let top_border = if selected == 0 { COLOR_ACCENT } else { COLOR_MUTED };
    fill_rect(buf, 83, 95, 300, 115, COLOR_SURFACE);
    fill_rect(buf, 83, 95, 8, 115, top_border);

    // Bottom card: CALENDAR
    let bot_border = if selected == 1 { COLOR_ACCENT } else { COLOR_MUTED };
    fill_rect(buf, 83, 245, 300, 115, COLOR_SURFACE);
    fill_rect(buf, 83, 245, 8, 115, bot_border);
}

fn render_timer(buf: &mut [u16], secs: u32, running: bool) {
    // Progress bar indicator across center
    let accent = if running { COLOR_ACCENT } else { COLOR_TEXT };
    let bar_w = ((secs.min(3600) * 300) / 3600) as i32;
    fill_rect(buf, 83, 220, 300, 16, COLOR_SURFACE);
    fill_rect(buf, 83, 220, bar_w, 16, accent);
    // Back pill
    fill_rect(buf, 173, 365, 120, 40, COLOR_SURFACE);
}

fn render_calendar(buf: &mut [u16], _month_offset: i8) {
    // Header bar
    fill_rect(buf, 103, 75, 260, 28, COLOR_ACCENT);
    // 7x5 Dot-matrix day grid
    for row in 0..5 {
        for col in 0..7 {
            let x = 105 + col * 38;
            let y = 125 + row * 40;
            let color = if row == 2 && col == 5 { COLOR_ACCENT } else { COLOR_SURFACE };
            fill_rect(buf, x, y, 28, 28, color);
        }
    }
    // Back pill
    fill_rect(buf, 173, 365, 120, 40, COLOR_SURFACE);
}

extern "C" {
    fn wp2_vibrate_and_chime();
}
