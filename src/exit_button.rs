use crate::model::Result;
use std::time::{Duration, Instant};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

pub const EXIT: u32 = WM_APP + 12;
pub const FRAME_TIMER: usize = 2;
const GRACE: Duration = Duration::from_millis(300);
const FADE_IN: f32 = 0.125;
const FADE_OUT: f32 = 0.18;

struct Fade {
    last: Instant,
    hold: Instant,
    showing: bool,
    level: f32,
}

impl Fade {
    fn new(now: Instant) -> Self {
        Self {
            last: now,
            hold: now,
            showing: false,
            level: 0.,
        }
    }

    fn update(&mut self, now: Instant, y: Option<i32>) -> u8 {
        // Keep the entire path from the monitor edge to the button safe.
        // Reverse from the current opacity if the pointer comes back mid-fade.
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        self.level = (self.level
            + if self.showing {
                dt / FADE_IN
            } else {
                -dt / FADE_OUT
            })
        .clamp(0., 1.);
        match y {
            Some(0..=10) => self.hold = now + GRACE,
            Some(11..=74) if self.showing || self.level > 0. => self.hold = now + GRACE,
            Some(11..=109) => (),
            _ => self.hold = now,
        }
        self.showing = now < self.hold;
        let t = self.level;
        (255. * t * t * (3. - 2. * t)).round() as u8
    }
}

unsafe extern "system" fn button_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => {
            let _ = SetCapture(hwnd);
        }
        WM_LBUTTONUP if GetCapture() == hwnd => {
            let _ = ReleaseCapture();
            let mut r = RECT::default();
            let x = lp.0 as i16 as i32;
            let y = (lp.0 >> 16) as i16 as i32;
            if GetClientRect(hwnd, &mut r).is_ok()
                && x >= 0
                && x < r.right
                && y >= 0
                && y < r.bottom
            {
                if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
                    let _ = PostMessageW(owner, EXIT, WPARAM(0), LPARAM(0));
                }
            }
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

// A small owned window avoids fading the X onto the opaque WebView2 shell.
// The website remains untouched and visible through every intermediate frame.
pub struct ExitButton {
    owner: HWND,
    hwnd: HWND,
    fade: Fade,
    ticking: bool,
    drawn: Option<(i32, i32, i32, bool, u8)>,
}

impl ExitButton {
    pub unsafe fn new(owner: HWND, label: &str) -> Result<Self> {
        let class = w!("WebDeck.Exit.1");
        let instance = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(button_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_HAND)?,
            ..Default::default()
        });
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            class,
            &HSTRING::from(label),
            WS_POPUP,
            0,
            0,
            0,
            0,
            owner,
            None,
            instance,
            None,
        )?;
        Ok(Self {
            owner,
            hwnd,
            fade: Fade::new(Instant::now()),
            ticking: false,
            drawn: None,
        })
    }

    pub unsafe fn tick(&mut self) -> Result<()> {
        let mut p = POINT::default();
        let mut r = RECT::default();
        let active = GetForegroundWindow() == self.owner
            && !IsIconic(self.owner).as_bool()
            && GetWindowRect(self.owner, &mut r).is_ok()
            && GetCursorPos(&mut p).is_ok();
        let dpi = GetDpiForWindow(self.owner).max(96) as i32;
        let y = (active && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom)
            .then(|| (p.y - r.top) * 96 / dpi);
        let opacity = self.fade.update(Instant::now(), y);
        let ticking = self.fade.showing || opacity > 0;
        if ticking != self.ticking {
            if ticking {
                SetTimer(self.owner, FRAME_TIMER, 16, None);
            } else {
                let _ = KillTimer(self.owner, FRAME_TIMER);
            }
            self.ticking = ticking;
        }
        if opacity == 0 || !active {
            if self.drawn.take().is_some() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            return Ok(());
        }
        let size = 48 * dpi / 96;
        let x = r.left + (r.right - r.left - size) / 2;
        let y = r.top + 14 * dpi / 96;
        let hover = (p.x - x - size / 2).pow(2) + (p.y - y - size / 2).pow(2) <= (size / 2).pow(2);
        let frame = (x, y, size, hover, opacity);
        if self.drawn != Some(frame) {
            self.paint(POINT { x, y }, size, hover, opacity)?;
            if self.drawn.is_none() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
            self.drawn = Some(frame);
        }
        Ok(())
    }

    unsafe fn paint(&self, pos: POINT, size: i32, hover: bool, opacity: u8) -> Result<()> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            let _ = DeleteObject(bitmap);
            return Err("overlay".into());
        }
        let saved = SelectObject(dc, bitmap);
        let data = std::slice::from_raw_parts_mut(pixels.cast::<u32>(), (size * size) as usize);
        for (i, pixel) in data.iter_mut().enumerate() {
            *pixel = button_pixel(i as i32 % size, i as i32 / size, size, hover);
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let result = UpdateLayeredWindow(
            self.hwnd,
            None,
            Some(&pos),
            Some(&SIZE { cx: size, cy: size }),
            dc,
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        let _ = SelectObject(dc, saved);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bitmap);
        result?;
        Ok(())
    }
}

// Premultiplied BGRA, with a one-pixel antialiased edge and rounded stroke ends.
fn button_pixel(x: i32, y: i32, size: i32, hover: bool) -> u32 {
    let scale = size as f32 / 48.;
    let local = |v: i32| ((v as f32 + 0.5) / scale - 24.).abs();
    let (a, b) = (local(x), local(y));
    let edge = 24. - a.hypot(b);
    let coverage = |distance: f32| (distance * scale + 0.5).clamp(0., 1.);
    let alpha = coverage(edge);
    let t = ((a + b) * 0.5).min(6.7);
    let ink = coverage(1.25 - (a - t).hypot(b - t)).max(coverage(1. - edge) * 0.82);
    let channel = |base: f32| ((base + (255. - base) * ink) * alpha).round() as u32;
    let [red, green, blue] = if hover {
        [21., 95., 210.]
    } else {
        [20., 43., 75.]
    };
    ((alpha * 255.).round() as u32) << 24 | channel(red) << 16 | channel(green) << 8 | channel(blue)
}

impl Drop for ExitButton {
    fn drop(&mut self) {
        unsafe {
            if self.ticking {
                let _ = KillTimer(self.owner, FRAME_TIMER);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_hover_fade_and_reversal() {
        let start = Instant::now();
        let mut fade = Fade::new(start);
        let mut at = |ms, y| fade.update(start + Duration::from_millis(ms), Some(y));
        assert_eq!(at(10, 38), 0);
        assert_eq!(at(20, 1), 0);
        assert!((1..255).contains(&at(75, 5)));
        assert_eq!(at(200, 40), 255);
        assert_eq!(at(5000, 50), 255);
        assert_eq!(at(5010, 400), 255);
        let half = at(5100, 400);
        assert!((120..=135).contains(&half));
        assert_eq!(at(5100, 40), half);
        assert!(at(5140, 40) > half);
        assert_eq!(at(5300, 40), 255);
        assert_eq!(at(5500, 85), 255);
        assert_eq!(at(5600, 85), 255);
        assert_eq!(at(5790, 85), 0);
    }
    #[test]
    fn fast_departure_has_no_grace_period() {
        let start = Instant::now();
        let mut fade = Fade::new(start);
        fade.update(start, Some(0));
        fade.update(start + Duration::from_millis(200), Some(200));
        assert_eq!(
            fade.update(start + Duration::from_millis(390), Some(200)),
            0
        );
        assert_eq!(button_pixel(0, 0, 84, false), 0);
        assert_eq!(button_pixel(42, 42, 84, false), 0xffffffff);
    }
}
