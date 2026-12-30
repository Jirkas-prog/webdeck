use crate::exit_button::ExitButton;
use crate::model::Result;
use serde_json::Value;
use windows::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub struct Fullscreen {
    hwnd: HWND,
    style: u32,
    placement: WINDOWPLACEMENT,
    pub button: ExitButton,
}

impl Fullscreen {
    pub unsafe fn enter(hwnd: HWND, label: &str) -> Result<Self> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).ok()?;
        let r = info.rcMonitor;
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        GetWindowPlacement(hwnd, &mut placement)?;
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if style & WS_VISIBLE.0 == 0 {
            placement.showCmd = SW_HIDE.0 as u32;
        }
        let saved = Self {
            hwnd,
            style,
            placement,
            button: ExitButton::new(hwnd, label)?,
        };
        let borderless = (style & !(WS_OVERLAPPEDWINDOW.0 | WS_MAXIMIZE.0)) | WS_POPUP.0;
        SetWindowLongW(hwnd, GWL_STYLE, borderless as i32);
        SetWindowPos(
            hwnd,
            HWND_TOP,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )?;
        Ok(saved)
    }
}
impl Drop for Fullscreen {
    fn drop(&mut self) {
        unsafe {
            if !IsWindow(self.hwnd).as_bool() {
                return;
            }
            SetWindowLongW(self.hwnd, GWL_STYLE, (self.style & !WS_MAXIMIZE.0) as i32);
            let _ = SetWindowPlacement(self.hwnd, &self.placement);
            let _ = SetWindowPos(
                self.hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
            );
        }
    }
}

// Expose only the shell's buttons through the separate site window. No markup
// or input handlers are injected into the site, even when it navigates.
pub unsafe fn overlay_regions(host: HWND, width: i32, height: i32, holes: &Value) -> Result<()> {
    let Some(holes) = holes.as_array().filter(|h| !h.is_empty()) else {
        SetWindowRgn(host, None, true);
        return Ok(());
    };
    let area = CreateRectRgn(0, 0, width, height);
    if area.is_invalid() {
        return Err("overlay".into());
    }
    for h in holes.iter().take(2) {
        let edge = |i: usize| h[i].as_i64().unwrap_or_default().clamp(-32000, 32000) as i32;
        let diameter = edge(4);
        let shape = CreateRoundRectRgn(
            edge(0),
            edge(1),
            edge(2) + 1,
            edge(3) + 1,
            diameter,
            diameter,
        );
        let result = CombineRgn(area, area, shape, RGN_DIFF);
        let _ = DeleteObject(shape);
        if result == RGN_ERROR {
            let _ = DeleteObject(area);
            return Err("overlay".into());
        }
    }
    // Windows owns the region only after a successful call.
    if SetWindowRgn(host, area, true) == 0 {
        let _ = DeleteObject(area);
        return Err("overlay".into());
    }
    Ok(())
}
