use crate::debug::emit_debug;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, State};

const CAPTION_RAIL_LOGICAL_WIDTH: u32 = 44;
const CAPTION_MIN_WIDTH: u32 = 420;
const CAPTION_MIN_HEIGHT: u32 = 124;

pub type OverlayState = Arc<Mutex<OverlayRuntimeState>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayReason {
    User,
    EngineStart,
    EngineStop,
}

impl OverlayReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::EngineStart => "engine_start",
            Self::EngineStop => "engine_stop",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct OverlayBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct OverlaySnapshot {
    pub visible: bool,
    pub manual_hidden_this_run: bool,
    pub click_through: bool,
    pub always_on_top: bool,
    pub visible_on_all_workspaces_requested: bool,
    pub fullscreen_assist_active: bool,
    pub engine_starting: bool,
    pub last_action: Option<String>,
    pub last_error: Option<String>,
    pub engine_running: bool,
    pub caption_bounds: Option<OverlayBounds>,
    pub caption_rail_bounds: Option<OverlayBounds>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct OverlayEvent {
    pub action: String,
    pub ts: u64,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayRuntimeState {
    visible: bool,
    manual_hidden: bool,
    click_through: bool,
    always_on_top: bool,
    visible_on_all_workspaces_requested: bool,
    fullscreen_assist_active: bool,
    engine_starting: bool,
    last_action: Option<String>,
    last_error: Option<String>,
    engine_running: bool,
    caption_bounds: Option<OverlayBounds>,
    caption_rail_bounds: Option<OverlayBounds>,
}

impl Default for OverlayRuntimeState {
    fn default() -> Self {
        Self {
            visible: false,
            manual_hidden: false,
            click_through: false,
            always_on_top: true,
            visible_on_all_workspaces_requested: true,
            fullscreen_assist_active: false,
            engine_starting: false,
            last_action: None,
            last_error: None,
            engine_running: false,
            caption_bounds: None,
            caption_rail_bounds: None,
        }
    }
}

impl OverlayRuntimeState {
    pub fn record_engine_starting(&mut self) {
        self.engine_starting = true;
        self.engine_running = false;
        if !self.manual_hidden {
            self.visible = true;
        }
        self.last_action = Some("engine_starting".to_string());
        self.last_error = None;
    }

    pub fn record_engine_started(&mut self) {
        self.engine_starting = false;
        self.engine_running = true;
        if !self.manual_hidden {
            self.visible = true;
        }
        self.last_action = Some("engine_started".to_string());
        self.last_error = None;
    }

    pub fn record_engine_stopped(&mut self) {
        self.engine_starting = false;
        self.engine_running = false;
        self.visible = false;
        self.manual_hidden = false;
        self.last_action = Some("engine_stopped".to_string());
        self.last_error = None;
    }

    pub fn show(&mut self, reason: OverlayReason) {
        self.visible = true;
        self.manual_hidden = false;
        self.last_action = Some(format!("overlay_show:{}", reason.as_str()));
        self.last_error = None;
    }

    pub fn hide(&mut self, reason: OverlayReason) {
        self.visible = false;
        match reason {
            OverlayReason::User => {
                if self.engine_running || self.engine_starting {
                    self.manual_hidden = true;
                }
            }
            OverlayReason::EngineStop => {
                self.manual_hidden = false;
            }
            OverlayReason::EngineStart => {}
        }
        self.last_action = Some(format!("overlay_hide:{}", reason.as_str()));
        self.last_error = None;
    }

    pub fn set_click_through(&mut self, enabled: bool) {
        self.click_through = enabled;
        self.last_action = Some(format!("overlay_click_through:{}", enabled));
        self.last_error = None;
    }

    pub fn set_always_on_top(&mut self, enabled: bool) {
        self.always_on_top = enabled;
        self.visible_on_all_workspaces_requested = enabled;
        self.fullscreen_assist_active = enabled;
        self.last_action = Some(format!("overlay_always_on_top:{}", enabled));
        self.last_error = None;
    }

    pub fn sync_bounds(&mut self, bounds: OverlayBounds, rail_bounds: OverlayBounds) {
        self.caption_bounds = Some(bounds);
        self.caption_rail_bounds = Some(rail_bounds);
        self.last_action = Some("overlay_sync_bounds".to_string());
        self.last_error = None;
    }

    fn set_last_error(&mut self, error: Option<String>) {
        self.last_error = error;
    }

    pub fn snapshot(&self) -> OverlaySnapshot {
        OverlaySnapshot {
            visible: self.visible,
            manual_hidden_this_run: self.manual_hidden,
            click_through: self.click_through,
            always_on_top: self.always_on_top,
            visible_on_all_workspaces_requested: self.visible_on_all_workspaces_requested,
            fullscreen_assist_active: self.fullscreen_assist_active,
            engine_starting: self.engine_starting,
            last_action: self.last_action.clone(),
            last_error: self.last_error.clone(),
            engine_running: self.engine_running,
            caption_bounds: self.caption_bounds.clone(),
            caption_rail_bounds: self.caption_rail_bounds.clone(),
        }
    }
}

#[tauri::command]
pub fn overlay_get_state(state: State<'_, OverlayState>) -> Result<OverlaySnapshot, String> {
    Ok(lock_overlay_state(state.inner())?.snapshot())
}

#[tauri::command]
pub fn overlay_show(
    app: AppHandle,
    state: State<'_, OverlayState>,
    reason: OverlayReason,
) -> Result<OverlaySnapshot, String> {
    apply_overlay_transition(&app, state.inner(), |overlay| overlay.show(reason))

}

#[tauri::command]
pub fn overlay_hide(
    app: AppHandle,
    state: State<'_, OverlayState>,
    reason: OverlayReason,
) -> Result<OverlaySnapshot, String> {
    apply_overlay_transition(&app, state.inner(), |overlay| overlay.hide(reason))

}

#[tauri::command]
pub fn overlay_set_click_through(
    app: AppHandle,
    state: State<'_, OverlayState>,
    enabled: bool,
) -> Result<OverlaySnapshot, String> {
    apply_overlay_transition(&app, state.inner(), |overlay| overlay.set_click_through(enabled))

}

#[tauri::command]
pub fn overlay_set_always_on_top(
    app: AppHandle,
    state: State<'_, OverlayState>,
    enabled: bool,
) -> Result<OverlaySnapshot, String> {
    apply_overlay_transition(&app, state.inner(), |overlay| overlay.set_always_on_top(enabled))

}

#[tauri::command]
pub fn overlay_sync_bounds(
    app: AppHandle,
    state: State<'_, OverlayState>,
    bounds: OverlayBounds,
) -> Result<OverlaySnapshot, String> {
    let scale = caption_scale_factor(&app);
    let rail_bounds = derive_caption_rail_bounds(&bounds, scale);
    apply_overlay_transition(&app, state.inner(), |overlay| {
        overlay.sync_bounds(bounds, rail_bounds)
    })
}

pub fn handle_engine_started(app: &AppHandle, state: &OverlayState) -> Result<(), String> {
    let _ = apply_overlay_transition(app, state, OverlayRuntimeState::record_engine_started)?;

    Ok(())
}

pub fn handle_engine_starting(app: &AppHandle, state: &OverlayState) -> Result<(), String> {
    let _ = apply_overlay_transition(app, state, OverlayRuntimeState::record_engine_starting)?;

    Ok(())
}

pub fn handle_engine_stopped(app: &AppHandle, state: &OverlayState) -> Result<(), String> {
    let _ = apply_overlay_transition(app, state, OverlayRuntimeState::record_engine_stopped)?;
    Ok(())
}

pub fn report_engine_overlay_follow_up_error(app: &AppHandle, action: &str, error: &str) {
    let message = format_engine_overlay_follow_up_error(action, error);
    emit_debug(app, "error", &message);
    let _ = app.emit("engine:error", message);
}

fn format_engine_overlay_follow_up_error(action: &str, error: &str) -> String {
    format!("Overlay sync failed during engine {action}: {error}")
}

fn apply_overlay_transition(
    app: &AppHandle,
    state: &OverlayState,
    update: impl FnOnce(&mut OverlayRuntimeState),
) -> Result<OverlaySnapshot, String> {
    let (snapshot, _initial_native_result) = {
        let mut overlay = lock_overlay_state(state)?;
        update(&mut overlay);
        let snapshot = overlay.snapshot();
        // Release lock before blocking window operations.
        (snapshot, Ok::<(), String>(()))
    };

    let native_result = warning_as_result(sync_overlay_runtime(app, &snapshot)?);

    {
        let mut overlay = lock_overlay_state(state)?;
        overlay.set_last_error(native_result.err());
        let final_snapshot = overlay.snapshot();
        return emit_overlay_snapshot_best_effort(app, state, final_snapshot);
    }
}

fn apply_runtime_effect(
    state: &OverlayState,
    update: impl FnOnce(&mut OverlayRuntimeState),
    native_result: Result<(), String>,
) -> Result<OverlaySnapshot, String> {
    let mut overlay = lock_overlay_state(state)?;
    update(&mut overlay);
    overlay.set_last_error(native_result.err());
    Ok(overlay.snapshot())
}

fn lock_overlay_state(
    state: &OverlayState,
) -> Result<std::sync::MutexGuard<'_, OverlayRuntimeState>, String> {
    state
        .lock()
        .map_err(|error| format!("Overlay state lock poisoned: {error}"))
}

fn emit_overlay_snapshot(app: &AppHandle, snapshot: &OverlaySnapshot) -> Result<(), String> {
    app.emit("overlay:state", snapshot)
        .map_err(|error| error.to_string())?;

    if let Some(action) = snapshot.last_action.clone() {
        app.emit(
            "overlay:event",
            OverlayEvent {
                action,
                ts: now_millis(),
                error: snapshot.last_error.clone(),
            },
        )
        .map_err(|error| error.to_string())?;
    }

    Ok(())
}

fn emit_overlay_snapshot_best_effort(
    app: &AppHandle,
    state: &OverlayState,
    snapshot: OverlaySnapshot,
) -> Result<OverlaySnapshot, String> {
    match emit_overlay_snapshot(app, &snapshot) {
        Ok(()) => Ok(snapshot),
        Err(error) => apply_runtime_effect(
            state,
            |_| {},
            Err(format!("Failed to emit overlay snapshot: {error}")),
        ),
    }
}

fn apply_always_on_top(app: &AppHandle, enabled: bool) -> Result<Option<String>, String> {
    let caption = caption_window(app)?;
    let warnings = std::cell::RefCell::new(Vec::new());

    apply_window_always_on_top(&caption, enabled, &warnings)?;
    if let Some(rail) = maybe_caption_rail_window(app) {
        if let Err(error) = apply_window_always_on_top(&rail, enabled, &warnings) {
            warnings.borrow_mut().push(format!(
                "Failed to update always-on-top for caption rail: {error}"
            ));
        }
    }

    if enabled
        && caption
            .is_visible()
            .map_err(|error| format!("Failed to read caption visibility: {error}"))?
    {
        crate::window::order_window_front(&caption)?;
        if let Some(rail) = maybe_caption_rail_window(app) {
            if let Err(error) = crate::window::order_window_front(&rail) {
                warnings
                    .borrow_mut()
                    .push(format!("Failed to bring caption rail to front: {error}"));
            }
        }
    }

    Ok(join_warnings(warnings.into_inner()))
}

fn set_window_visible(window: &tauri::WebviewWindow, visible: bool) -> Result<(), String> {
    if visible {
        window.show().map_err(|error| {
            format!(
                "Failed to show overlay window '{}': {error}",
                window.label()
            )
        })?;
        crate::window::order_window_front(window)?;
        Ok(())
    } else {
        window.hide().map_err(|error| {
            format!(
                "Failed to hide overlay window '{}': {error}",
                window.label()
            )
        })
    }
}

fn apply_window_always_on_top(
    window: &tauri::WebviewWindow,
    enabled: bool,
    warnings: &std::cell::RefCell<Vec<String>>,
) -> Result<(), String> {
    window.set_always_on_top(enabled).map_err(|error| {
        format!(
            "Failed to update always-on-top for '{}': {error}",
            window.label()
        )
    })?;

    if let Err(error) = window.set_visible_on_all_workspaces(enabled) {
        warnings.borrow_mut().push(format!(
            "Failed to request all-workspaces visibility for '{}': {error}",
            window.label()
        ));
    }

    crate::window::set_fullscreen_auxiliary(window, enabled)?;
    crate::window::set_overlay_window_level(window, enabled)
}

fn sync_overlay_runtime(
    app: &AppHandle,
    snapshot: &OverlaySnapshot,
) -> Result<Option<String>, String> {
    let mut warnings = Vec::new();
    if let Some(warning) = apply_always_on_top(app, snapshot.always_on_top)? {
        warnings.push(warning);
    }
    caption_window(app)?
        .set_ignore_cursor_events(snapshot.click_through)
        .map_err(|error| format!("Failed to update caption click-through: {error}"))?;
    if let Some(rail) = maybe_caption_rail_window(app) {
        if let Err(error) = rail.set_ignore_cursor_events(false) {
            warnings.push(format!("Failed to keep caption rail interactive: {error}"));
        }
    }
    if snapshot.visible {
        if let Err(error) = reconcile_caption_window_geometry(app) {
            warnings.push(format!(
                "Failed to reconcile caption window geometry: {error}"
            ));
        }
    }
    sync_overlay_visibility(app, snapshot, &mut warnings)?;

    Ok(join_warnings(warnings))
}

fn caption_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("caption")
        .ok_or("Caption window not found".to_string())
}

fn maybe_caption_rail_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("caption-rail")
}

fn resolve_caption_monitor(
    caption: &tauri::WebviewWindow,
    position: &PhysicalPosition<i32>,
    size: &PhysicalSize<u32>,
) -> Result<Option<tauri::window::Monitor>, String> {
    if let Some(monitor) = caption
        .current_monitor()
        .map_err(|error| format!("Failed to read current monitor: {error}"))?
    {
        return Ok(Some(monitor));
    }

    let center_x = position.x as f64 + size.width as f64 / 2.0;
    let center_y = position.y as f64 + size.height as f64 / 2.0;

    if let Some(monitor) = caption
        .monitor_from_point(center_x, center_y)
        .map_err(|error| format!("Failed to resolve monitor from point: {error}"))?
    {
        return Ok(Some(monitor));
    }

    caption
        .primary_monitor()
        .map_err(|error| format!("Failed to read primary monitor: {error}"))
}

fn clamp_caption_bounds_to_work_area(
    bounds: &OverlayBounds,
    work_area: &PhysicalRect<i32, u32>,
) -> OverlayBounds {
    let max_width = work_area.size.width.max(1);
    let max_height = work_area.size.height.max(1);
    let final_width = bounds.width.max(CAPTION_MIN_WIDTH.min(max_width)).min(max_width);
    let final_height = bounds
        .height
        .max(CAPTION_MIN_HEIGHT.min(max_height))
        .min(max_height);

    let work_x = i64::from(work_area.position.x);
    let work_y = i64::from(work_area.position.y);
    let work_width = i64::from(work_area.size.width);
    let work_height = i64::from(work_area.size.height);
    let width = i64::from(final_width);
    let height = i64::from(final_height);

    let max_x = (work_x + work_width - width).max(work_x);
    let max_y = (work_y + work_height - height).max(work_y);
    let next_x = i64::from(bounds.x).clamp(work_x, max_x) as i32;
    let next_y = i64::from(bounds.y).clamp(work_y, max_y) as i32;

    OverlayBounds {
        x: next_x,
        y: next_y,
        width: final_width,
        height: final_height,
    }
}


fn clamp_caption_bounds_to_monitor(
    bounds: &OverlayBounds,
    monitor: &tauri::window::Monitor,
) -> OverlayBounds {
    clamp_caption_bounds_to_work_area(bounds, monitor.work_area())
}

fn apply_caption_bounds(
    caption: &tauri::WebviewWindow,
    current: &OverlayBounds,
    next: &OverlayBounds,
) -> Result<(), String> {
    if current.width != next.width || current.height != next.height {
        caption
            .set_size(PhysicalSize::new(next.width, next.height))
            .map_err(|error| {
                format!("Failed to resize caption window into monitor bounds: {error}")
            })?;
    }

    if current.x != next.x || current.y != next.y {
        caption
            .set_position(PhysicalPosition::new(next.x, next.y))
            .map_err(|error| {
                format!("Failed to reposition caption window into monitor bounds: {error}")
            })?;
    }

    Ok(())
}

pub fn constrain_caption_window_to_monitor(app: &AppHandle) -> Result<OverlayBounds, String> {
    let caption = caption_window(app)?;
    let position = caption
        .outer_position()
        .map_err(|error| format!("Failed to read caption position: {error}"))?;
    let size = caption
        .outer_size()
        .map_err(|error| format!("Failed to read caption size: {error}"))?;

    let current_bounds = OverlayBounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };

    let Some(monitor) = resolve_caption_monitor(&caption, &position, &size)? else {
        return Ok(current_bounds);
    };

    let next_bounds = clamp_caption_bounds_to_monitor(&current_bounds, &monitor);
    apply_caption_bounds(&caption, &current_bounds, &next_bounds)?;

    Ok(next_bounds)
}

fn derive_caption_rail_bounds(bounds: &OverlayBounds, scale: f64) -> OverlayBounds {
    let rail_width = ((CAPTION_RAIL_LOGICAL_WIDTH as f64) * scale).round() as u32;
    let rail_width = rail_width.min(bounds.width.max(rail_width));

    OverlayBounds {
        x: bounds.x + bounds.width as i32 - rail_width as i32,
        y: bounds.y,
        width: rail_width,
        height: bounds.height.max(1),
    }
}

fn caption_scale_factor(app: &AppHandle) -> f64 {
    caption_window(app)
        .and_then(|w| w.scale_factor().map_err(|e| e.to_string()))
        .unwrap_or(1.0)
}

fn sync_caption_rail_bounds(app: &AppHandle, bounds: &OverlayBounds) -> Result<(), String> {
    let rail = maybe_caption_rail_window(app).ok_or("Caption rail window not found".to_string())?;

    rail.set_position(PhysicalPosition::new(bounds.x, bounds.y))
        .map_err(|error| format!("Failed to position caption rail window: {error}"))?;
    rail.set_size(PhysicalSize::new(bounds.width, bounds.height))
        .map_err(|error| format!("Failed to resize caption rail window: {error}"))?;

    Ok(())
}

pub fn sync_caption_rail_to_caption_window(app: &AppHandle) -> Result<(), String> {
    let caption = caption_window(app)?;
    let position = caption
        .outer_position()
        .map_err(|error| format!("Failed to read caption position: {error}"))?;
    let size = caption
        .outer_size()
        .map_err(|error| format!("Failed to read caption size: {error}"))?;

    let bounds = OverlayBounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };

    let scale = caption_scale_factor(app);
    sync_caption_rail_bounds(app, &derive_caption_rail_bounds(&bounds, scale))
}

pub fn reconcile_caption_window_position(app: &AppHandle) -> Result<(), String> {
    let caption = caption_window(app)?;
    let position = caption
        .outer_position()
        .map_err(|error| format!("Failed to read caption position: {error}"))?;
    let size = caption
        .outer_size()
        .map_err(|error| format!("Failed to read caption size: {error}"))?;

    let current_bounds = OverlayBounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };

    let next_bounds = if let Some(monitor) = resolve_caption_monitor(&caption, &position, &size)? {
        clamp_caption_bounds_to_monitor(&current_bounds, &monitor)
    } else {
        current_bounds.clone()
    };

    if current_bounds.x != next_bounds.x || current_bounds.y != next_bounds.y {
        caption
            .set_position(PhysicalPosition::new(next_bounds.x, next_bounds.y))
            .map_err(|error| {
                format!("Failed to reposition caption window into monitor bounds: {error}")
            })?;
    }

    if maybe_caption_rail_window(app).is_some() {
        let scale = caption_scale_factor(app);
        sync_caption_rail_bounds(app, &derive_caption_rail_bounds(&next_bounds, scale))?;
    }

    Ok(())
}

pub fn reconcile_caption_window_geometry(app: &AppHandle) -> Result<(), String> {
    let bounds = constrain_caption_window_to_monitor(app)?;

    if maybe_caption_rail_window(app).is_some() {
        let scale = caption_scale_factor(app);
        sync_caption_rail_bounds(app, &derive_caption_rail_bounds(&bounds, scale))?;
    }

    Ok(())
}

fn sync_overlay_visibility(
    app: &AppHandle,
    snapshot: &OverlaySnapshot,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let caption = caption_window(app)?;

    if snapshot.visible {
        set_window_visible(&caption, true)?;
    } else {
        if let Some(rail) = maybe_caption_rail_window(app) {
            if let Err(error) = set_window_visible(&rail, false) {
                warnings.push(error);
            }
        }
        return set_window_visible(&caption, false);
    }

    if let Some(rail) = maybe_caption_rail_window(app) {
        if snapshot.click_through {
            // Always read the live caption window position instead of using the
            // potentially-stale snapshot bounds (which may lag behind auto height
            // adjustments driven by ResizeObserver / content changes).
            if let Err(error) = sync_caption_rail_to_caption_window(app) {
                warnings.push(error);
            }

            if let Err(error) = set_window_visible(&rail, true) {
                warnings.push(error);
            }
        } else if let Err(error) = set_window_visible(&rail, false) {
            warnings.push(error);
        }
    }

    Ok(())
}

fn join_warnings(warnings: Vec<String>) -> Option<String> {
    if warnings.is_empty() {
        None
    } else {
        Some(warnings.join("; "))
    }
}

fn warning_as_result(warning: Option<String>) -> Result<(), String> {
    match warning {
        Some(warning) => Err(warning),
        None => Ok(()),
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Registers an NSWorkspace `activeSpaceDidChange` observer that re-raises the
/// caption window whenever the user switches Spaces (including switching to and
/// from a dedicated full-screen app Space).
///
/// macOS Spaces does not automatically update the z-order of windows that join
/// all Spaces after a space transition — calling `orderFrontRegardless` in the
/// notification handler ensures the overlay stays on top.
pub fn start_space_change_watcher(app: AppHandle, state: OverlayState) {
    #[cfg(target_os = "macos")]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }

        // All AppKit/NSWorkspace calls must happen on the main thread.
        let _ = app.clone().run_on_main_thread(move || {
            use block2::RcBlock;
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            use objc2_app_kit::{NSWorkspace, NSWorkspaceActiveSpaceDidChangeNotification};
            use objc2_foundation::NSNotification;
            use std::ptr::NonNull;

            let app_for_block = app.clone();
            let state_for_block = state.clone();

            let block = RcBlock::new(move |_: NonNull<NSNotification>| {
                // This closure is called on the main thread by NSWorkspace.
                let active = state_for_block
                    .lock()
                    .ok()
                    .map(|s| s.always_on_top && s.visible)
                    .unwrap_or(false);

                if !active {
                    return;
                }

                // Re-raise both windows. We are on the main thread so we call
                // AppKit APIs directly without going through run_on_main_thread.
                for label in ["caption", "caption-rail"] {
                    if let Some(win) = app_for_block.get_webview_window(label) {
                        if let Ok(ns_win_ptr) = win.ns_window() {
                            let ns_win = ns_win_ptr as *mut AnyObject;
                            if !ns_win.is_null() {
                                unsafe {
                                    let _: () = msg_send![ns_win, orderFrontRegardless];
                                }
                            }
                        }
                    }
                }
            });

            unsafe {
                let workspace = NSWorkspace::sharedWorkspace();
                let nc = workspace.notificationCenter();
                let observer = nc.addObserverForName_object_queue_usingBlock(
                    Some(NSWorkspaceActiveSpaceDidChangeNotification),
                    None,
                    None,
                    &block,
                );
                // Leak the observer token — the observation must stay active for
                // the entire app lifetime.
                std::mem::forget(observer);
                // nc, workspace, and block are dropped here; the notification
                // center has retained its own copy of the block, so it lives on.
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, state);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        apply_runtime_effect, clamp_caption_bounds_to_work_area,
        format_engine_overlay_follow_up_error, OverlayBounds, OverlayReason, OverlayRuntimeState,
    };
    use tauri::{PhysicalPosition, PhysicalRect, PhysicalSize};

    #[test]
    fn runtime_effect_updates_engine_state_even_when_native_sync_fails() {
        let state = std::sync::Arc::new(std::sync::Mutex::new(OverlayRuntimeState::default()));

        let snapshot = apply_runtime_effect(
            &state,
            OverlayRuntimeState::record_engine_stopped,
            Err("hide failed".to_string()),
        )
        .expect("runtime effect should not fail for native sync errors");

        assert!(!snapshot.engine_running);
        assert!(!snapshot.visible);
        assert_eq!(snapshot.last_action.as_deref(), Some("engine_stopped"));
        assert_eq!(snapshot.last_error.as_deref(), Some("hide failed"));
    }

    #[test]
    fn overlay_follow_up_error_message_is_user_visible() {
        assert_eq!(
            format_engine_overlay_follow_up_error("start", "caption window not found"),
            "Overlay sync failed during engine start: caption window not found"
        );
    }

    #[test]
    fn sync_bounds_updates_caption_bounds() {
        let mut state = OverlayRuntimeState::default();
        let bounds = OverlayBounds {
            x: 320,
            y: 60,
            width: 640,
            height: 160,
        };
        let rail_bounds = OverlayBounds {
            x: 916,
            y: 60,
            width: 44,
            height: 160,
        };

        state.sync_bounds(bounds.clone(), rail_bounds.clone());

        let snapshot = state.snapshot();
        assert_eq!(snapshot.caption_bounds, Some(bounds));
        assert_eq!(snapshot.caption_rail_bounds, Some(rail_bounds));
        assert_eq!(snapshot.last_action.as_deref(), Some("overlay_sync_bounds"));
    }

    #[test]
    fn clamp_caption_bounds_keeps_overlay_inside_monitor_work_area() {
        let work_area = PhysicalRect {
            position: PhysicalPosition::new(0, 25),
            size: PhysicalSize::new(1512, 945),
        };

        let clamped = clamp_caption_bounds_to_work_area(
            &OverlayBounds {
                x: 1280,
                y: 860,
                width: 720,
                height: 240,
            },
            &work_area,
        );

        assert_eq!(
            clamped,
            OverlayBounds {
                x: 792,
                y: 730,
                width: 720,
                height: 240,
            }
        );
    }

    #[test]
    fn clamp_caption_bounds_expands_minimum_size_without_leaving_monitor() {
        let work_area = PhysicalRect {
            position: PhysicalPosition::new(0, 25),
            size: PhysicalSize::new(1512, 945),
        };

        let clamped = clamp_caption_bounds_to_work_area(
            &OverlayBounds {
                x: 1300,
                y: 910,
                width: 200,
                height: 80,
            },
            &work_area,
        );

        assert_eq!(
            clamped,
            OverlayBounds {
                x: 1092,
                y: 846,
                width: 420,
                height: 124,
            }
        );
    }

    #[test]
    fn engine_start_shows_overlay_when_not_manually_hidden() {
        let mut state = OverlayRuntimeState::default();

        let default_snapshot = state.snapshot();
        assert!(!default_snapshot.visible);
        assert!(!default_snapshot.manual_hidden_this_run);
        assert!(!default_snapshot.click_through);
        assert!(default_snapshot.always_on_top);
        assert!(default_snapshot.visible_on_all_workspaces_requested);
        assert!(!default_snapshot.fullscreen_assist_active);
        assert!(!default_snapshot.engine_starting);
        assert!(default_snapshot.caption_bounds.is_none());

        state.set_click_through(true);
        let click_through_snapshot = state.snapshot();
        assert!(click_through_snapshot.click_through);
        assert_eq!(
            click_through_snapshot.last_action.as_deref(),
            Some("overlay_click_through:true")
        );

        state.set_always_on_top(false);
        let always_on_top_snapshot = state.snapshot();
        assert!(!always_on_top_snapshot.always_on_top);
        assert!(!always_on_top_snapshot.visible_on_all_workspaces_requested);
        assert!(!always_on_top_snapshot.fullscreen_assist_active);
        assert_eq!(
            always_on_top_snapshot.last_action.as_deref(),
            Some("overlay_always_on_top:false")
        );

        state.set_always_on_top(true);
        state.record_engine_starting();

        let starting_snapshot = state.snapshot();
        assert!(starting_snapshot.engine_starting);
        assert!(!starting_snapshot.engine_running);
        assert_eq!(starting_snapshot.last_action.as_deref(), Some("engine_starting"));

        state.record_engine_started();
        state.hide(OverlayReason::User);
        state.show(OverlayReason::EngineStart);

        let shown_snapshot = state.snapshot();
        assert!(shown_snapshot.visible);
        assert!(!shown_snapshot.manual_hidden_this_run);
        assert_eq!(
            shown_snapshot.last_action.as_deref(),
            Some("overlay_show:engine_start")
        );

        state.record_engine_started();

        let snapshot = state.snapshot();
        assert!(!snapshot.engine_starting);
        assert!(snapshot.engine_running);
        assert!(snapshot.visible);
        assert!(!snapshot.manual_hidden_this_run);
        assert!(snapshot.always_on_top);
        assert!(snapshot.visible_on_all_workspaces_requested);
        assert!(snapshot.fullscreen_assist_active);
        assert!(snapshot.click_through);
        assert_eq!(snapshot.last_action.as_deref(), Some("engine_started"));
    }

    #[test]
    fn user_hide_during_running_session_marks_manual_hidden() {
        let mut state = OverlayRuntimeState::default();
        state.record_engine_started();

        state.hide(OverlayReason::User);
        state.hide(OverlayReason::EngineStart);

        let snapshot = state.snapshot();
        assert!(!snapshot.engine_starting);
        assert!(snapshot.engine_running);
        assert!(!snapshot.visible);
        assert!(snapshot.manual_hidden_this_run);
        assert!(!snapshot.fullscreen_assist_active);
        assert!(snapshot.caption_bounds.is_none());
        assert_eq!(
            snapshot.last_action.as_deref(),
            Some("overlay_hide:engine_start")
        );
    }

    #[test]
    fn user_hide_during_engine_start_marks_manual_hidden() {
        let mut state = OverlayRuntimeState::default();
        state.record_engine_starting();
        state.hide(OverlayReason::User);
        state.record_engine_started();

        let snapshot = state.snapshot();
        assert!(!snapshot.engine_starting);
        assert!(snapshot.engine_running);
        assert!(!snapshot.visible);
        assert!(snapshot.manual_hidden_this_run);
    }

    #[test]
    fn engine_stop_clears_manual_hidden_and_hides_overlay() {
        let mut state = OverlayRuntimeState::default();
        state.record_engine_started();
        state.hide(OverlayReason::User);
        state.hide(OverlayReason::EngineStop);

        let hidden_snapshot = state.snapshot();
        assert!(!hidden_snapshot.engine_starting);
        assert!(hidden_snapshot.engine_running);
        assert!(!hidden_snapshot.visible);
        assert!(!hidden_snapshot.manual_hidden_this_run);
        assert_eq!(
            hidden_snapshot.last_action.as_deref(),
            Some("overlay_hide:engine_stop")
        );

        state.record_engine_stopped();

        let snapshot = state.snapshot();
        assert!(!snapshot.engine_starting);
        assert!(!snapshot.engine_running);
        assert!(!snapshot.visible);
        assert!(!snapshot.manual_hidden_this_run);
        assert!(!snapshot.fullscreen_assist_active);
        assert!(snapshot.caption_bounds.is_none());
        assert_eq!(snapshot.last_action.as_deref(), Some("engine_stopped"));
    }
}
