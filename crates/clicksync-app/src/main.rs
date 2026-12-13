#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn log_fatal(message: &str) {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        let path = std::path::PathBuf::from(dir).join("ClickSync");
        let _ = std::fs::create_dir_all(&path);
        let _ = std::fs::write(path.join("last-error.log"), message);
    }
}

#[cfg(all(windows, not(debug_assertions)))]
fn show_fatal_dialog(message: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::PCWSTR;

    let title: Vec<u16> = "ClickSync Mouse Tester\0".encode_utf16().collect();
    let body: Vec<u16> = format!("{message}\0").encode_utf16().collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(all(windows, not(debug_assertions))))]
fn show_fatal_dialog(_message: &str) {}

fn main() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_fatal(&format!("ClickSync panic: {info}\n"));
        default_hook(info);
    }));
    if let Err(error) = clicksync_app::ui::run() {
        let message = format!("ClickSync failed: {error}");
        eprintln!("{message}");
        log_fatal(&format!("{message}\n"));
        show_fatal_dialog(&message);
        std::process::exit(1);
    }
}
