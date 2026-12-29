use crate::model::{home, Result};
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
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
const CLASS: PCWSTR = w!("WebDeck.Main.1");
const TICK: u32 = WM_APP + 10;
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
        WM_SIZE => resize(hwnd),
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
    shell: ICoreWebView2,
    site: ICoreWebView2,
    viewer: ICoreWebView2Controller,
    port: Rc<Cell<u16>>,
    first_page: Rc<Cell<bool>>,
    pub active: u64,
    pub tx: Sender<Value>,
}
impl Views {
    unsafe fn create(hwnd: HWND, tx: Sender<Value>) -> Result<Self> {
        let env = environment()?;
        let ctrl = controller(&env, hwnd)?;
        let shell = ctrl.CoreWebView2()?;
        SHELL.with(|c| *c.borrow_mut() = Some(ctrl.clone()));
        resize(hwnd);
        ctrl.SetIsVisible(true)?;
        let viewer = controller(&env, hwnd)?;
        viewer.SetIsVisible(false)?;
        let site = viewer.CoreWebView2()?;
        let port = Rc::new(Cell::new(0));
        let mut token = Default::default();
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
        shell.NavigateToString(&HSTRING::from(html()))?;
        Ok(Self {
            shell,
            site,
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
    pub fn hide(&mut self) {
        unsafe {
            let _ = self.viewer.SetIsVisible(false);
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
    pub fn controls(&self, msg: &Value) -> Result<()> {
        if msg["action"] == "snapshot" {
            return self.snapshot(msg);
        }
        if self.active == 0 {
            return Ok(());
        }
        unsafe {
            match msg["action"].as_str().unwrap_or_default() {
                "back" => self.site.GoBack()?,
                "forward" => self.site.GoForward()?,
                "reload" => self.site.Reload()?,
                "devtools" => self.site.OpenDevToolsWindow()?,
                "rect" => {
                    let px = |key: &str| {
                        msg[key]
                            .as_f64()
                            .unwrap_or_default()
                            .round()
                            .clamp(0., 32000.) as i32
                    };
                    let r = RECT {
                        left: px("x"),
                        top: px("y"),
                        right: px("right"),
                        bottom: px("bottom"),
                    };
                    if r.right > r.left && r.bottom > r.top {
                        self.viewer.SetBounds(r)?;
                        self.viewer.SetIsVisible(true)?
                    } else {
                        self.viewer.SetIsVisible(false)?
                    }
                }
                _ => (),
            }
        }
        Ok(())
    }
}
pub fn html() -> String {
    let js = concat!(
        include_str!("ui/app.js"),
        "\n",
        include_str!("ui/review.js"),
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
                include_str!("ui/review.css")
            ),
        )
        .replace("/*CODE*/", js)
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
        let (tx, rx) = mpsc::channel();
        let mut views = Views::create(hwnd, tx)?;
        let mut app = crate::app::App::new()?;
        #[cfg(feature = "smoke")]
        trace("app ready");
        #[cfg(not(feature = "smoke"))]
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        SetTimer(hwnd, 1, 80, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.message == WM_TIMER && msg.hwnd == hwnd || msg.message == TICK {
                while let Ok(m) = rx.try_recv() {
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
                app.poll(&mut views);
            } else {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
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
    fn only_the_selected_loopback_site() {
        assert!(!super::allowed("http://127.0.0.1:80861/", 8086));
        assert!(!super::allowed("http://127.0.0.1:8086@example.org/", 8086));
        assert!(super::allowed("http://127.0.0.1:8086/?lang=cs", 8086));
    }
}
