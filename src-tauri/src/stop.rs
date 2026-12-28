use std::sync::{Mutex, PoisonError};

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW};
use windows::core::HSTRING;

static OPEN_BOX: Mutex<()> = Mutex::new(());

/// The app can't start. Windows' own message box says why, and its OK ends the program.
pub fn stop_with_message(product_name: &str, reason: &str) -> ! {
    // After an open box, or that one would vanish with the program before it is read.
    let _open_box = OPEN_BOX.lock().unwrap_or_else(PoisonError::into_inner);
    draw_box(product_name, &format!("The app can't start.\n\n{reason}"));
    std::process::exit(1)
}

/// Waits until the student has closed the box. While one is open, a second one is left out.
pub fn show_message(product_name: &str, words: &str) {
    if let Ok(_open_box) = OPEN_BOX.try_lock() {
        draw_box(product_name, words);
    }
}

#[allow(unsafe_code)]
fn draw_box(product_name: &str, words: &str) {
    let text = HSTRING::from(words);
    let title = HSTRING::from(product_name);
    let style = MB_OK | MB_ICONERROR | MB_SETFOREGROUND;
    // SAFETY: both texts end with a zero and live until the call returns. No window owns the box.
    unsafe { MessageBoxW(None, &text, &title, style) };
}
