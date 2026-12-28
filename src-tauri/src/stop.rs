use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW};
use windows::core::HSTRING;

/// The app can't start. Windows' own message box says why, and its OK ends the program.
#[allow(unsafe_code)]
pub fn stop_with_message(product_name: &str, reason: &str) -> ! {
    let text = HSTRING::from(format!("The app can't start.\n\n{reason}"));
    let title = HSTRING::from(product_name);
    let style = MB_OK | MB_ICONERROR | MB_SETFOREGROUND;
    // SAFETY: both texts end with a zero and live until the call returns. No window owns the box.
    unsafe { MessageBoxW(None, &text, &title, style) };
    std::process::exit(1)
}
