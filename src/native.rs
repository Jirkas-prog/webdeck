use crate::model::{home, Result};
use crate::screen::{overlay_regions, Fullscreen};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc::{self, Sender},
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Interface, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::GetSysColorBrush,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
#[cfg(not(feature = "smoke"))]
const CLASS: PCWSTR = w!("WebDeck.Main.1");
#[cfg(feature = "smoke")]
const CLASS: PCWSTR = w!("WebDeck.Test.1");
const TICK: u32 = WM_APP + 10;
// Native window menus and resizing can dispatch our wakeup inside a nested pump.
thread_local! { static DEFERRED_WAKE: Cell<bool> = const { Cell::new(false) }; }
// Wake the GUI only when a WebView callback or background Git query produces a message.
#[derive(Clone)]
pub struct Events {
    owner: usize,
    queue: Sender<Value>,
}
impl Events {
    pub fn send(&self, value: Value) -> std::result::Result<(), mpsc::SendError<Value>> {
        self.queue.send(value)?;
        unsafe {
            let _ = PostMessageW(HWND(self.owner as _), TICK, WPARAM(0), LPARAM(0));
        }
        Ok(())
    }
}
thread_local! { static COLORS_CHANGED: Cell<bool> = const { Cell::new(false) }; }

pub fn system_dark() -> bool {
    use windows::Win32::System::Registry::*;
    let mut value = 1u32;
    let mut size = 4;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
        .is_ok()
            && value == 0
    }
}
unsafe fn title_color(hwnd: HWND, dark: bool) {
    use windows::Win32::Graphics::Dwm::*;
    let flag = BOOL::from(dark);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        (&flag as *const BOOL).cast(),
        4,
    );
}
#[cfg(feature = "smoke")]
fn trace(m: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home().join("trace.log"))
    {
        let _ = writeln!(f, "{}", m.chars().take(100).collect::<String>());
    }
}
thread_local! {static SHELL:RefCell<Option<ICoreWebView2Controller>>=const{RefCell::new(None)};}
unsafe fn resize(hwnd: HWND) {
    let mut r = RECT::default();
    let _ = GetClientRect(hwnd, &mut r);
    SHELL.with(|c| {
        if let Some(ctrl) = c.borrow().as_ref() {
            let _ = ctrl.SetBounds(r);
        }
    });
}
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        TICK => DEFERRED_WAKE.set(true),
        WM_SIZE => resize(hwnd),
        WM_SETTINGCHANGE | WM_THEMECHANGED => {
            COLORS_CHANGED.set(true);
            let _ = PostMessageW(hwnd, TICK, WPARAM(0), LPARAM(0));
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_GETMINMAXINFO => {
            let m = &mut *(lp.0 as *mut MINMAXINFO);
            let d = GetDpiForWindow(hwnd).max(96) as i32;
            m.ptMinTrackSize = POINT {
                x: 740 * d / 96,
                y: 520 * d / 96,
            };
        }
        WM_DPICHANGED => {
            let r = *(lp.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}
unsafe fn environment() -> Result<ICoreWebView2Environment> {
    let (tx, rx) = mpsc::channel();
    let dir = HSTRING::from(home().join("browser").as_os_str());
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |h| {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &dir, None, &h)?;
            Ok(())
        }),
        Box::new(move |r, env| {
            r?;
            let _ = tx.send(env);
            Ok(())
        }),
    )
    .map_err(|e| e.to_string())?;
    rx.recv()?.ok_or("WebView2 environment".into())
}
unsafe fn controller(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
) -> Result<ICoreWebView2Controller> {
    let (tx, rx) = mpsc::channel();
    let env = env.clone();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |h| {
            env.CreateCoreWebView2Controller(hwnd, &h)?;
            Ok(())
        }),
        Box::new(move |r, ctrl| {
            r?;
            let _ = tx.send(ctrl);
            Ok(())
        }),
    )
    .map_err(|e| e.to_string())?;
    rx.recv()?.ok_or("WebView2 controller".into())
}
fn allowed(url: &str, port: u16) -> bool {
    url == "about:blank" || (port > 0 && url.starts_with(&format!("http://127.0.0.1:{port}/")))
}
const ZOOM: [u32; 17] = [
    25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400, 500,
];
fn zoom_step(current: u32, step: i64) -> u32 {
    if step == 0 {
        100
    } else if step > 0 {
        ZOOM.into_iter().find(|&v| v > current).unwrap_or(500)
    } else {
        ZOOM.into_iter().rev().find(|&v| v < current).unwrap_or(25)
    }
}
unsafe fn zoom_percent(controller: &ICoreWebView2Controller) -> windows::core::Result<u32> {
    let mut factor = 1.0;
    controller.ZoomFactor(&mut factor)?;
    Ok((factor * 100.0).round() as u32)
}
unsafe fn shortcuts(ctrl: &ICoreWebView2Controller, hwnd: HWND, tx: Events) -> Result<()> {
    let mut token = Default::default();
    ctrl.add_AcceleratorKeyPressed(
        &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            let Some(a) = args else { return Ok(()) };
            let mut key = 0;
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            a.KeyEventKind(&mut kind)?;
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                return Ok(());
            }
            a.VirtualKey(&mut key)?;
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let fullscreen = GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION.0 == 0;
            let command = match (VIRTUAL_KEY(key as u16), ctrl) {
                (VK_F11, false) => "fullscreen",
                (VK_ESCAPE, false) if fullscreen => "exit",
                (VK_ADD | VK_OEM_PLUS, true) => "zoomIn",
                (VK_SUBTRACT | VK_OEM_MINUS, true) => "zoomOut",
                (VK_NUMPAD0 | VK_0, true) => "zoomReset",
                _ => return Ok(()),
            };
            let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            a.PhysicalKeyStatus(&mut status)?;
            a.SetHandled(true)?;
            if !status.WasKeyDown.as_bool() || command.starts_with("zoom") {
                let _ = tx.send(json!({"type":"shortcut","command":command}));
            }
            Ok(())
        })),
        &mut token,
    )?;
    Ok(())
}
fn preview_png(stream: &IStream) -> Result<String> {
    unsafe {
        let mut size = 0u64;
        stream.Seek(0, STREAM_SEEK_END, Some(&mut size))?;
        if size == 0 || size > 24 * 1024 * 1024 {
            return Err("captureSize".into());
        }
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut bytes = vec![0u8; size as usize];
        let mut read = 0u32;
        stream
            .Read(bytes.as_mut_ptr().cast(), size as u32, Some(&mut read))
            .ok()?;
        if u64::from(read) != size || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("captureFailed".into());
        }
        Ok(STANDARD.encode(bytes))
    }
}
pub struct Views {
    hwnd: HWND,
    screen: Option<Fullscreen>,
    clipped: bool,
    shell: ICoreWebView2,
    site: ICoreWebView2,
    preview_host: HWND,
    viewer: ICoreWebView2Controller,
    port: Rc<Cell<u16>>,
    first_page: Rc<Cell<bool>>,
    pub active: u64,
    pub tx: Events,
}
impl Views {
    unsafe fn create(hwnd: HWND, tx: Events, dark: bool) -> Result<Self> {
        let env = environment()?;
        let ctrl = controller(&env, hwnd)?;
        let shell = ctrl.CoreWebView2()?;
        SHELL.with(|c| *c.borrow_mut() = Some(ctrl.clone()));
        resize(hwnd);
        ctrl.SetIsVisible(true)?;
        // Two WebView2 controls sharing a parent can paint in the wrong order.
        // Give the preview its own clipped child and position that child explicitly.
        let preview_host = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            None,
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            hwnd,
            None,
            GetModuleHandleW(None)?,
            None,
        )?;
        let viewer = controller(&env, preview_host)?;
        viewer.SetIsVisible(false)?;
        let site = viewer.CoreWebView2()?;
        let port = Rc::new(Cell::new(0));
        let mut token = Default::default();
        for controller in [&ctrl, &viewer] {
            shortcuts(controller, hwnd, tx.clone())?;
        }
        let sender = tx.clone();
        viewer.add_ZoomFactorChanged(
            &ZoomFactorChangedEventHandler::create(Box::new(move |v, _| {
                if let Some(v) = v {
                    let _ = sender
                        .send(json!({"type":"zoom","percent":zoom_percent(&v)?,"changed":true}));
                }
                Ok(())
            })),
            &mut token,
        )?;
        let sender = tx.clone();
        viewer.add_GotFocus(
            &FocusChangedEventHandler::create(Box::new(move |_, _| {
                let _ = sender.send(json!({"type":"siteFocus"}));
                Ok(())
            })),
            &mut token,
        )?;
        for browser in [&site, &shell] {
            let prefs = browser.Settings()?;
            prefs.SetIsStatusBarEnabled(false)?;
            prefs.SetAreHostObjectsAllowed(false)?;
        }
        let prefs = shell.Settings()?;
        prefs.SetAreDefaultContextMenusEnabled(false)?;
        prefs.SetIsZoomControlEnabled(false)?;
        prefs.SetAreDevToolsEnabled(false)?;
        site.Settings()?.SetIsWebMessageEnabled(false)?;
        let sender = tx.clone();
        shell.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut src = PWSTR::null();
                    args.Source(&mut src)?;
                    let src = take_pwstr(src);
                    #[cfg(feature = "smoke")]
                    trace(&format!("message {src}"));
                    if src != "about:blank" {
                        return Ok(());
                    }
                    let mut text = PWSTR::null();
                    args.WebMessageAsJson(&mut text)?;
                    let text = take_pwstr(text);
                    #[cfg(feature = "smoke")]
                    trace(&text);
                    if let Ok(msg) = serde_json::from_str(&text) {
                        let _ = sender.send(msg);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        // NavigateToString reports the first navigation as a generated data URI.
        // Accept this bootstrap exactly once, then lock the privileged shell.
        let bootstrap = Cell::new(true);
        shell.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut p = PWSTR::null();
                    a.Uri(&mut p)?;
                    let url = take_pwstr(p);
                    #[cfg(feature = "smoke")]
                    trace(&format!("navigate {url}"));
                    let initial = bootstrap.replace(false)
                        && (url == "about:blank" || url.starts_with("data:text/html"));
                    a.SetCancel(!initial)?
                }
                Ok(())
            })),
            &mut token,
        )?;
        shell.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetHandled(true)?
                }
                Ok(())
            })),
            &mut token,
        )?;
        let origin = port.clone();
        let events = tx.clone();
        site.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut p = PWSTR::null();
                    a.Uri(&mut p)?;
                    if !allowed(&take_pwstr(p), origin.get()) {
                        a.SetCancel(true)?;
                        let _ = events.send(json!({"type":"error","error":"localOnly"}));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let origin = port.clone();
        let events = tx.clone();
        site.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |v, args| {
                if let (Some(v), Some(a)) = (v, args) {
                    a.SetHandled(true)?;
                    let mut p = PWSTR::null();
                    a.Uri(&mut p)?;
                    let uri = take_pwstr(p);
                    if allowed(&uri, origin.get()) {
                        v.Navigate(&HSTRING::from(uri))?
                    } else {
                        let _ = events.send(json!({"type":"error","error":"localOnly"}));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let events = tx.clone();
        let first_page = Rc::new(Cell::new(true));
        let reset_history = first_page.clone();
        let current_port = port.clone();
        site.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |browser, _| {
                if let Some(b) = browser {
                    let mut p = PWSTR::null();
                    b.Source(&mut p)?;
                    let url = take_pwstr(p);
                    if url == "about:blank" || !allowed(&url, current_port.get()) {
                        return Ok(());
                    }
                    let mut back = BOOL(0);
                    let mut fwd = BOOL(0);
                    if reset_history.replace(false) {
                        // Keep browser Back within the selected project and revision.
                        let _ = b.CallDevToolsProtocolMethod(
                            w!("Page.resetNavigationHistory"),
                            w!("{}"),
                            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
                        );
                    } else {
                        b.CanGoBack(&mut back)?;
                        b.CanGoForward(&mut fwd)?;
                    }
                    let _ = events.send(json!({"type":"address","url":url,"back":back.as_bool(),"forward":fwd.as_bool()}));
                }
                Ok(())
            })),
            &mut token,
        )?;
        let events = tx.clone();
        site.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |b, a| {
                if let (Some(browser), Some(a)) = (b, a) {
                    let mut source = PWSTR::null();
                    browser.Source(&mut source)?;
                    let url = take_pwstr(source);
                    if url == "about:blank" {
                        return Ok(());
                    }
                    let mut ok = BOOL(0);
                    a.IsSuccess(&mut ok)?;
                    let mut status = 0;
                    if let Ok(details) = a.cast::<ICoreWebView2NavigationCompletedEventArgs2>() {
                        let _ = details.HttpStatusCode(&mut status);
                    }
                    let _ = events.send(
                        json!({"type":"loaded","success":ok.as_bool(),"url":url,"http":status}),
                    );
                }
                Ok(())
            })),
            &mut token,
        )?;
        #[cfg(feature = "smoke")]
        trace("starting shell");
        shell.NavigateToString(&HSTRING::from(html(dark)))?;
        Ok(Self {
            hwnd,
            screen: None,
            clipped: false,
            shell,
            site,
            preview_host,
            viewer,
            active: 0,
            port,
            first_page,
            tx,
        })
    }
    pub fn send(&self, msg: impl std::borrow::Borrow<Value>) {
        unsafe {
            let _ = self
                .shell
                .PostWebMessageAsJson(&HSTRING::from(msg.borrow().to_string()));
        }
    }
    fn leave_fullscreen(&mut self) {
        if self.screen.take().is_some() {
            self.send(json!({"type":"fullscreen","enabled":false}));
        }
    }
    unsafe fn update_exit_button(&mut self) {
        if self
            .screen
            .as_mut()
            .is_some_and(|s| s.button.tick().is_err())
        {
            self.leave_fullscreen();
            self.send(json!({"type":"error","error":"overlay"}));
        }
    }
    fn conceal_preview(&mut self) -> Result<()> {
        self.leave_fullscreen();
        unsafe {
            let _ = ShowWindow(self.preview_host, SW_HIDE);
            self.viewer.SetIsVisible(false)?;
        }
        Ok(())
    }
    pub fn hide(&mut self) {
        let _ = self.conceal_preview();
        unsafe {
            if self.active != 0 {
                let _ = self.site.Stop();
                let _ = self.site.Navigate(w!("about:blank"));
            }
        }
        self.active = 0;
        self.first_page.set(true);
        self.port.set(0)
    }
    pub fn visit(&mut self, id: u64, port: u16, path: &str) -> Result<()> {
        if !path.starts_with('/') || path.contains(['\r', '\n', '\\']) {
            return Err("invalid".into());
        }
        self.active = id;
        self.port.set(port);
        unsafe {
            self.site
                .Navigate(&HSTRING::from(format!("http://127.0.0.1:{port}{path}")))?
        }
        Ok(())
    }
    fn snapshot(&self, msg: &Value) -> Result<()> {
        use windows::Win32::UI::Shell::SHCreateMemStream;
        let id = self.active;
        if id == 0 || msg["id"] != id {
            return Err("captureFailed".into());
        }
        let tx = self.tx.clone();
        let token = msg["token"].as_u64().unwrap_or_default();
        // Only capture the embedded site. No filesystem, clipboard or desktop access.
        unsafe {
            let stream = SHCreateMemStream(None).ok_or("captureFailed")?;
            let keep = stream.clone();
            self.site.CapturePreview(
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                &stream,
                &CapturePreviewCompletedHandler::create(Box::new(move |result| {
                    let mut m = json!({"type":"snapshot","id":id,"token":token});
                    if let Ok(png) = result
                        .map_err(|_| "captureFailed")
                        .and_then(|_| preview_png(&keep).map_err(|_| "captureFailed"))
                    {
                        m["png"] = Value::String(png);
                    }
                    let _ = tx.send(m);
                    Ok(())
                })),
            )?;
        }
        Ok(())
    }
    pub fn controls(&mut self, msg: &Value) -> Result<()> {
        if msg["action"] == "snapshot" {
            return self.snapshot(msg);
        }
        if self.active == 0 {
            return Ok(());
        }
        unsafe {
            match msg["action"].as_str().unwrap_or_default() {
                "fullscreen" if msg["id"] == self.active => {
                    if msg["enabled"] == true && self.screen.is_none() {
                        let label = msg["label"].as_str().unwrap_or("Exit full screen (Esc)");
                        self.screen = Some(Fullscreen::enter(self.hwnd, label)?);
                        self.send(json!({"type":"fullscreen","enabled":true}));
                        let _ = self
                            .viewer
                            .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                    } else if msg["enabled"] == false {
                        self.leave_fullscreen();
                    }
                }
                "zoom" if msg["id"] == self.active => {
                    let step = msg["step"].as_i64();
                    if let Some(step) = step {
                        let target = zoom_step(zoom_percent(&self.viewer)?, step);
                        self.viewer.SetZoomFactor(target as f64 / 100.)?;
                    }
                    self.send(json!({"type":"zoom","percent":zoom_percent(&self.viewer)?,"changed":step.is_some()}));
                }
                "back" => self.site.GoBack()?,
                "forward" => self.site.GoForward()?,
                "reload" => self.site.Reload()?,
                "scrollTop" if msg["id"] == self.active => self.site.ExecuteScript(
                    w!("window.scrollTo({top:0,left:0,behavior:'instant'})"),
                    None,
                )?,
                "devtools" => self.site.OpenDevToolsWindow()?,
                "rect" => {
                    if (msg["full"] == true) != self.screen.is_some() {
                        return Ok(());
                    }
                    let px = |key: &str| {
                        msg[key]
                            .as_f64()
                            .unwrap_or_default()
                            .round()
                            .clamp(0., 32000.) as i32
                    };
                    let (x, y) = (px("x"), px("y"));
                    let (width, height) = (px("right") - x, px("bottom") - y);
                    if width <= 0 || height <= 0 {
                        return self.conceal_preview();
                    }
                    let clipped = msg["holes"].as_array().is_some_and(|h| !h.is_empty());
                    if clipped || self.clipped {
                        overlay_regions(self.preview_host, width, height, &msg["holes"])?;
                        self.clipped = clipped;
                    }
                    self.viewer.SetBounds(RECT {
                        left: 0,
                        top: 0,
                        right: width,
                        bottom: height,
                    })?;
                    SetWindowPos(
                        self.preview_host,
                        HWND_TOP,
                        x,
                        y,
                        width,
                        height,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    )?;
                    self.viewer.NotifyParentWindowPositionChanged()?;
                    self.viewer.SetIsVisible(true)?;
                }
                _ => (),
            }
        }
        Ok(())
    }
}
pub fn html(dark: bool) -> String {
    let js = concat!(
        include_str!("ui/app.js"),
        "\n",
        include_str!("ui/review.js"),
        "\n",
        include_str!("ui/display.js"),
        "\n",
        include_str!("ui/shelf.js"),
        "\nsend('ready')\n"
    );
    #[cfg(feature = "smoke")]
    let js = &format!(
        "{}\nwindow.verifyMerge={};window.partialFixture={};\n{}",
        js,
        json!(std::env::var("WEBDECK_CHECK_MERGE")
            .ok()
            .filter(|s| crate::model::valid_hash(s))),
        std::env::var("WEBDECK_PARTIAL_FIXTURE").as_deref() == Ok("1"),
        include_str!("../tests/ui.js")
    );
    include_str!("ui/index.html")
        .replace(
            "/*STYLE*/",
            concat!(
                include_str!("ui/style.css"),
                "\n",
                include_str!("ui/review.css"),
                "\n",
                include_str!("ui/display.css"),
                "\n",
                include_str!("ui/shelf.css")
            ),
        )
        .replace("/*THEME*/", if dark { "dark" } else { "light" })
        .replace("/*CODE*/", js)
}
// CapturePreview also works for an occluded control. Inspect the actual
// stacking order, ignoring the test window's deliberately hidden parent.
#[cfg(feature = "smoke")]
unsafe fn front_layer(hwnd: HWND) -> Result<Value> {
    let mut top = GetTopWindow(hwnd)?;
    while GetWindowLongW(top, GWL_STYLE) as u32 & WS_VISIBLE.0 == 0 {
        top = GetWindow(top, GW_HWNDNEXT)?;
    }
    let mut bounds = RECT::default();
    GetWindowRect(top, &mut bounds)?;
    let mut origin = POINT::default();
    windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut origin).ok()?;
    Ok(
        json!({"type":"layer", "bounds":[bounds.left - origin.x, bounds.top - origin.y,
        bounds.right - origin.x, bounds.bottom - origin.y]}),
    )
}
pub fn window() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let other = FindWindowW(CLASS, None).unwrap_or_default();
        if !other.0.is_null() {
            if IsIconic(other).as_bool() {
                let _ = ShowWindow(other, SW_RESTORE);
            }
            let _ = SetForegroundWindow(other);
            return Ok(());
        }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let h: HINSTANCE = GetModuleHandleW(None)?.into();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: h,
            lpszClassName: CLASS,
            // MAKEINTRESOURCEW(1) refers to the icon in app.rc.
            hIcon: LoadIconW(h, PCWSTR(std::ptr::without_provenance(1)))?,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: GetSysColorBrush(windows::Win32::Graphics::Gdi::COLOR_WINDOW),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut work = RECT::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut work as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
        let scale = GetDpiForSystem() as f32 / 96.;
        let width = (work.right - work.left - 20).min((1180. * scale) as i32);
        let height = (work.bottom - work.top - 20).min((772. * scale) as i32);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            w!("WebDeck"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            (work.left + work.right - width) / 2,
            (work.top + work.bottom - height) / 2,
            width,
            height,
            None,
            None,
            h,
            None,
        )?;
        let (queue, rx) = mpsc::channel();
        let tx = Events {
            owner: hwnd.0 as usize,
            queue,
        };
        let mut app = crate::app::App::new()?;
        let mut dark = app.dark();
        title_color(hwnd, dark);
        let mut views = Views::create(hwnd, tx, dark)?;
        #[cfg(feature = "smoke")]
        trace("app ready");
        #[cfg(not(feature = "smoke"))]
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let mut timer = None;
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.hwnd == hwnd && msg.message == crate::exit_button::EXIT {
                views.leave_fullscreen();
                let _ = PostMessageW(hwnd, TICK, WPARAM(0), LPARAM(0));
                continue;
            }
            if msg.hwnd == hwnd
                && msg.message == WM_TIMER
                && msg.wParam.0 == crate::exit_button::FRAME_TIMER
            {
                views.update_exit_button();
                continue;
            }
            if msg.hwnd == hwnd && matches!(msg.message, WM_TIMER | TICK) {
                while let Ok(m) = rx.try_recv() {
                    if m["action"] == "prefs" || m["action"] == "ready" {
                        COLORS_CHANGED.set(true);
                    }
                    #[cfg(feature = "smoke")]
                    if m["action"] == "timer" {
                        views.send(json!({"type":"timer","ms":timer}));
                        continue;
                    }
                    #[cfg(feature = "smoke")]
                    if m["action"] == "layer" {
                        views.send(front_layer(hwnd)?);
                        continue;
                    }
                    #[cfg(feature = "smoke")]
                    if m["action"] == "capture" {
                        use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
                        let name = if m["compare"] == true {
                            "comparison.png"
                        } else if m["detail"] == true {
                            "detail.png"
                        } else {
                            "library.png"
                        };
                        let dest = HSTRING::from(home().join(name).as_os_str());
                        let stream = SHCreateStreamOnFileEx(&dest, 0x1011, 0, true, None)?;
                        let keep = stream.clone();
                        views.shell.CapturePreview(
                            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                            &stream,
                            &CapturePreviewCompletedHandler::create(Box::new(move |result| {
                                drop(keep);
                                result
                            })),
                        )?;
                        continue;
                    }
                    #[cfg(feature = "smoke")]
                    if m["action"] == "testDone" {
                        std::fs::write(home().join("smoke-result.json"), m.to_string())?;
                        let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                        continue;
                    }
                    if let Err(e) = app.dispatch(&mut views, &m) {
                        views.send(json!({"type":"error","error":e.to_string()}))
                    }
                }
                if COLORS_CHANGED.replace(false) {
                    let updated = app.dark();
                    if dark != updated {
                        dark = updated;
                        title_color(hwnd, dark);
                        views.send(json!({"type":"appearance","dark":dark}));
                    }
                }
                if msg.message == WM_TIMER {
                    app.poll(&mut views);
                    views.update_exit_button();
                }
                let next = app.timer_ms(views.screen.is_some());
                if next != timer {
                    if let Some(ms) = next {
                        SetTimer(hwnd, 1, ms, None);
                    } else {
                        let _ = KillTimer(hwnd, 1);
                    }
                    timer = next;
                }
            } else {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if DEFERRED_WAKE.replace(false) {
                    let _ = PostMessageW(hwnd, TICK, WPARAM(0), LPARAM(0));
                }
            }
        }
        drop(app);
        let _ = views.viewer.Close();
        SHELL.with(|c| {
            if let Some(v) = c.borrow_mut().take() {
                let _ = v.Close();
            }
        });
        drop(views);
        CoUninitialize();
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn zoom_steps_cover_native_wheel_values_and_limits() {
        for (now, step, expected) in [
            (25, -1, 25),
            (500, 1, 500),
            (113, -1, 110),
            (113, 1, 125),
            (80, 0, 100),
        ] {
            assert_eq!(super::zoom_step(now, step), expected);
        }
    }
    #[test]
    fn only_the_selected_loopback_site() {
        assert!(!super::allowed("http://127.0.0.1:80861/", 8086));
        assert!(!super::allowed("http://127.0.0.1:8086@example.org/", 8086));
        assert!(super::allowed("http://127.0.0.1:8086/?lang=cs", 8086));
    }
}
