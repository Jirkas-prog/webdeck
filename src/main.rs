#![windows_subsystem = "windows"]
mod app;
mod check;
mod exit_button;
mod job;
mod model;
mod native;
mod offline;
mod retrieve;
mod screen;
mod server;
mod storage;
fn main() -> model::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--worker") {
        return server::child();
    }
    if args.get(1).map(String::as_str) == Some("--check-project") {
        return check::check(&args);
    }
    #[cfg(feature = "smoke")]
    if std::env::var("WEBDECK_SMOKE").as_deref() != Ok("1") {
        return Err("Use build/Test.ps1".into());
    }
    if let Err(e) = native::window() {
        #[cfg(feature = "smoke")]
        {
            let _ = std::fs::write(model::home().join("smoke-error.log"), e.to_string());
        }
        #[cfg(not(feature="smoke"))]
        rfd::MessageDialog::new().set_title("WebDeck").set_description(format!("WebDeck nelze spustit. Zkontroluj WebView2 a nastavení.\nWebDeck could not open. Check WebView2 and settings.\n{e}")).show();
        return Err(e);
    }
    Ok(())
}
