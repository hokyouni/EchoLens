#[cfg(target_os = "macos")]
use tauri::Manager;

use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "macos")]
use objc2::runtime::AnyObject;

static CLICK_THROUGH_ENABLED: AtomicBool = AtomicBool::new(false);

/// Set whether the caption window ignores cursor events with proper forwarding.
/// On macOS, this uses NSWindow's ignoresMouseEvents property with acceptsMouseMovedEvents.
#[cfg(target_os = "macos")]
#[tauri::command]
pub async fn set_caption_ignore_cursor(
    app: tauri::AppHandle,
    ignore: bool,
) -> Result<(), String> {
    use objc2::msg_send;

    CLICK_THROUGH_ENABLED.store(ignore, Ordering::SeqCst);

    let Some(window) = app.get_webview_window("caption") else {
        return Err("Caption window not found".to_string());
    };

    // Get the native NSWindow handle
    let ns_window = window
        .ns_window()
        .map_err(|e| format!("Failed to get NSWindow: {}", e))?;

    // SAFETY: ns_window returns a valid NSWindow pointer
    unsafe {
        let ns_window_obj: *mut AnyObject = ns_window as *mut _;

        // Call setIgnoresMouseEvents:
        let _: () = msg_send![ns_window_obj, setIgnoresMouseEvents: ignore];

        // Always ensure the window accepts mouse moved events for tracking
        let _: () = msg_send![ns_window_obj, setAcceptsMouseMovedEvents: true];
    }

    Ok(())
}

/// Get the current global mouse position.
/// Returns (x, y) in screen coordinates.
#[cfg(target_os = "macos")]
#[tauri::command]
pub fn get_mouse_position() -> Result<(f64, f64), String> {
    use objc2::msg_send;
    use objc2::runtime::AnyClass;
    use objc2_foundation::NSPoint;

    // SAFETY: NSEvent class methods are safe to call
    unsafe {
        let ns_event_class: &AnyClass = objc2::class!(NSEvent);
        // Get the current mouse location in screen coordinates
        let mouse_loc: NSPoint = msg_send![ns_event_class, mouseLocation];
        Ok((mouse_loc.x, mouse_loc.y))
    }
}

/// Get the caption window's frame (position and size).
/// Returns (x, y, width, height) in screen coordinates.
#[cfg(target_os = "macos")]
#[tauri::command]
pub async fn get_caption_frame(app: tauri::AppHandle) -> Result<(f64, f64, f64, f64), String> {
    use objc2::msg_send;
    use objc2_foundation::NSRect;

    let Some(window) = app.get_webview_window("caption") else {
        return Err("Caption window not found".to_string());
    };

    let ns_window = window
        .ns_window()
        .map_err(|e| format!("Failed to get NSWindow: {}", e))?;

    unsafe {
        let ns_window_obj: *mut AnyObject = ns_window as *mut _;

        // Get the frame in screen coordinates
        let frame: NSRect = msg_send![ns_window_obj, frame];
        Ok((frame.origin.x, frame.origin.y, frame.size.width, frame.size.height))
    }
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub async fn set_caption_ignore_cursor(
    _app: tauri::AppHandle,
    _ignore: bool,
) -> Result<(), String> {
    Err("Not implemented on this platform".to_string())
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub fn get_mouse_position() -> Result<(f64, f64), String> {
    Err("Not implemented on this platform".to_string())
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub async fn get_caption_frame(_app: tauri::AppHandle) -> Result<(f64, f64, f64, f64), String> {
    Err("Not implemented on this platform".to_string())
}
