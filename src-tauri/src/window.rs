#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSWindow as AppKitWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
#[cfg(target_os = "macos")]
use tauri::Manager;
#[cfg(target_os = "macos")]
use tauri_nspanel::{
    tauri_panel, CollectionBehavior as PanelCollectionBehavior, StyleMask, WebviewWindowExt,
};

#[cfg(target_os = "macos")]
tauri_panel! {
    panel!(OverlayPanel {
        config: {
            can_become_key_window: true,
            can_become_main_window: false,
            becomes_key_only_if_needed: true,
            is_floating_panel: true,
            hides_on_deactivate: false
        }
    })
}

#[cfg(target_os = "macos")]
fn overlay_panel_style_mask(resizable: bool) -> NSWindowStyleMask {
    let mut style = StyleMask::empty().borderless().nonactivating_panel();
    if resizable {
        style = style.resizable();
    }
    style.into()
}

#[cfg(target_os = "macos")]
fn overlay_panel_collection_behavior() -> NSWindowCollectionBehavior {
    PanelCollectionBehavior::new()
        .can_join_all_spaces()
        .full_screen_auxiliary()
        .full_screen_disallows_tiling()
        .into()
}

#[cfg(target_os = "macos")]
fn overlay_window_level(enabled: bool) -> objc2_app_kit::NSWindowLevel {
    if enabled {
        NSFloatingWindowLevel
    } else {
        NSNormalWindowLevel
    }
}

#[cfg(target_os = "macos")]
fn configure_overlay_panel<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    resizable: bool,
) -> Result<(), String> {
    let panel = window.to_panel::<OverlayPanel<R>>().map_err(|error| {
        format!(
            "Failed to convert overlay window '{}' to NSPanel: {error}",
            window.label()
        )
    })?;

    panel.set_style_mask(overlay_panel_style_mask(resizable));
    panel.set_collection_behavior(overlay_panel_collection_behavior());
    panel.set_hides_on_deactivate(false);
    panel.set_floating_panel(true);
    panel.set_level(overlay_window_level(true) as i64);

    Ok(())
}

#[cfg(target_os = "macos")]
pub fn configure_overlay_panels<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> Result<(), String> {
    let caption = app
        .get_webview_window("caption")
        .ok_or("Caption window not found while configuring overlay panel".to_string())?;
    configure_overlay_panel(&caption, true)?;

    if let Some(rail) = app.get_webview_window("caption-rail") {
        configure_overlay_panel(&rail, false)?;
    }

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn configure_overlay_panels<R: tauri::Runtime>(
    _app: &tauri::AppHandle<R>,
) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "macos")]
fn overlay_collection_behavior(
    current: NSWindowCollectionBehavior,
    enabled: bool,
) -> NSWindowCollectionBehavior {
    let mut behavior = current;

    // The overlay should never become a primary/full-screen tile participant.
    behavior &= !NSWindowCollectionBehavior::FullScreenPrimary;
    behavior &= !NSWindowCollectionBehavior::FullScreenNone;
    behavior &= !NSWindowCollectionBehavior::FullScreenAllowsTiling;

    if enabled {
        // AppKit only allows a window to appear in the same Space as a
        // full-screen window when it is marked as a full-screen auxiliary.
        // Keep CanJoinAllSpaces so the overlay remains present across Space
        // switches, and disallow tiling so it is never treated as a split-view
        // participant.
        behavior |= NSWindowCollectionBehavior::CanJoinAllSpaces;
        behavior |= NSWindowCollectionBehavior::FullScreenAuxiliary;
        behavior |= NSWindowCollectionBehavior::FullScreenDisallowsTiling;
        behavior &= !NSWindowCollectionBehavior::MoveToActiveSpace;
        behavior &= !NSWindowCollectionBehavior::Stationary;
    } else {
        behavior &= !NSWindowCollectionBehavior::CanJoinAllSpaces;
        behavior &= !NSWindowCollectionBehavior::MoveToActiveSpace;
        behavior &= !NSWindowCollectionBehavior::Stationary;
        behavior &= !NSWindowCollectionBehavior::FullScreenAuxiliary;
        behavior &= !NSWindowCollectionBehavior::FullScreenDisallowsTiling;
    }

    behavior
}

#[cfg(target_os = "macos")]
fn with_ns_window_on_main_thread<R, F>(
    window: &tauri::WebviewWindow<R>,
    action: &'static str,
    f: F,
) -> Result<(), String>
where
    R: tauri::Runtime,
    F: FnOnce(&AppKitWindow) -> Result<(), String> + Send + 'static,
{
    // AppKit window mutations must run on the main thread or macOS aborts the process.
    let dispatch_window = window.clone();
    let native_window = window.clone();
    let label = native_window.label().to_string();
    let (tx, rx) = std::sync::mpsc::channel();

    dispatch_window
        .run_on_main_thread(move || {
            let result = (|| {
                let ns_window = native_window.ns_window().map_err(|error| {
                    format!("Failed to get NSWindow for '{label}' while {action}: {error}")
                })? as *mut AppKitWindow;
                let ns_window = unsafe {
                    ns_window.as_ref().ok_or_else(|| {
                        format!("NSWindow pointer was null for '{label}' while {action}")
                    })?
                };

                f(ns_window)
            })();

            let _ = tx.send(result);
        })
        .map_err(|error| format!("Failed to schedule {action} on main thread: {error}"))?;

    rx.recv_timeout(std::time::Duration::from_secs(5))
        .map_err(|_| format!("Timed out waiting for main-thread result while {action}"))?
}

#[cfg(target_os = "macos")]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    enabled: bool,
) -> Result<(), String> {
    with_ns_window_on_main_thread(
        window,
        "updating fullscreen auxiliary behavior",
        move |ns_window| {
            let behavior = overlay_collection_behavior(ns_window.collectionBehavior(), enabled);
            ns_window.setCollectionBehavior(behavior);

            Ok(())
        },
    )
}

#[cfg(target_os = "macos")]
pub fn set_overlay_window_level<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    enabled: bool,
) -> Result<(), String> {
    with_ns_window_on_main_thread(window, "updating window level", move |ns_window| {
        let level = overlay_window_level(enabled);
        ns_window.setLevel(level);

        Ok(())
    })
}

#[cfg(target_os = "macos")]
pub fn order_window_front<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
) -> Result<(), String> {
    with_ns_window_on_main_thread(window, "bringing window to front", |ns_window| {
        ns_window.orderFrontRegardless();
        Ok(())
    })
}

#[cfg(not(target_os = "macos"))]
pub fn set_fullscreen_auxiliary<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
    _enabled: bool,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_overlay_window_level<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
    _enabled: bool,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn order_window_front<R: tauri::Runtime>(
    _window: &tauri::WebviewWindow<R>,
) -> Result<(), String> {
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::{
        overlay_collection_behavior, overlay_panel_collection_behavior, overlay_panel_style_mask,
        overlay_window_level,
    };
    use objc2_app_kit::{NSFloatingWindowLevel, NSWindowCollectionBehavior, NSWindowStyleMask};

    #[test]
    fn enabling_overlay_behavior_keeps_fullscreen_auxiliary_and_all_spaces_flags() {
        let behavior = overlay_collection_behavior(
            NSWindowCollectionBehavior::MoveToActiveSpace
                | NSWindowCollectionBehavior::FullScreenAllowsTiling,
            true,
        );

        assert!(behavior.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
        assert!(behavior.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
        assert!(behavior.contains(NSWindowCollectionBehavior::FullScreenDisallowsTiling));
        assert!(!behavior.contains(NSWindowCollectionBehavior::MoveToActiveSpace));
        assert!(!behavior.contains(NSWindowCollectionBehavior::FullScreenAllowsTiling));
    }

    #[test]
    fn disabling_overlay_behavior_clears_overlay_specific_fullscreen_flags() {
        let behavior = overlay_collection_behavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::FullScreenDisallowsTiling
                | NSWindowCollectionBehavior::Stationary,
            false,
        );

        assert!(!behavior.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
        assert!(!behavior.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
        assert!(!behavior.contains(NSWindowCollectionBehavior::FullScreenDisallowsTiling));
        assert!(!behavior.contains(NSWindowCollectionBehavior::Stationary));
    }

    #[test]
    fn overlay_panel_style_is_nonactivating_and_borderless() {
        let resizable = overlay_panel_style_mask(true);
        assert!(resizable.contains(NSWindowStyleMask::Borderless));
        assert!(resizable.contains(NSWindowStyleMask::NonactivatingPanel));
        assert!(resizable.contains(NSWindowStyleMask::Resizable));

        let fixed = overlay_panel_style_mask(false);
        assert!(fixed.contains(NSWindowStyleMask::Borderless));
        assert!(fixed.contains(NSWindowStyleMask::NonactivatingPanel));
        assert!(!fixed.contains(NSWindowStyleMask::Resizable));
    }

    #[test]
    fn overlay_panel_collection_behavior_supports_fullscreen_spaces() {
        let behavior = overlay_panel_collection_behavior();

        assert!(behavior.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
        assert!(behavior.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
        assert!(behavior.contains(NSWindowCollectionBehavior::FullScreenDisallowsTiling));
    }

    #[test]
    fn overlay_window_level_uses_standard_floating_level() {
        assert_eq!(overlay_window_level(true), NSFloatingWindowLevel);
    }
}
