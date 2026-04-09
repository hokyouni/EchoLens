use crate::debug::emit_debug;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State};

pub type OverlayState = Arc<Mutex<OverlayRuntimeState>>;
const CAPTION_RAIL_WIDTH: u32 = 40;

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
            last_action: None,
            last_error: None,
            engine_running: false,
            caption_bounds: None,
            caption_rail_bounds: None,
        }
    }
}

impl OverlayRuntimeState {
    pub fn record_engine_started(&mut self) {
        self.engine_running = true;
        if !self.manual_hidden {
            self.visible = true;
        }
        self.last_action = Some("engine_started".to_string());
        self.last_error = None;
    }

    // This models the engine session ending. It clears session-scoped overlay
    // state, unlike hide(OverlayReason::EngineStop), which only records a hide
    // action without changing engine_running.
    pub fn record_engine_stopped(&mut self) {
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

    // This records a direct overlay visibility change. It intentionally does not
    // change engine_running, unlike record_engine_stopped(), which models the
    // whole session ending and resets session-scoped visibility state.
    pub fn hide(&mut self, reason: OverlayReason) {
        self.visible = false;
        match reason {
            OverlayReason::User => {
                if self.engine_running {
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

    pub fn sync_rail_bounds(&mut self, bounds: OverlayBounds) {
        let rail_bounds = rail_bounds_for(&bounds, CAPTION_RAIL_WIDTH);
        self.caption_bounds = Some(bounds.clone());
        self.caption_rail_bounds = Some(rail_bounds);
        self.last_action = Some("overlay_sync_rail_bounds".to_string());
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
            last_action: self.last_action.clone(),
            last_error: self.last_error.clone(),
            engine_running: self.engine_running,
            caption_bounds: self.caption_bounds.clone(),
            caption_rail_bounds: self.caption_rail_bounds.clone(),
        }
    }
}

pub fn rail_bounds_for(caption: &OverlayBounds, rail_width: u32) -> OverlayBounds {
    OverlayBounds {
        x: caption.x.saturating_add(caption.width as i32),
        y: caption.y,
        width: rail_width,
        height: caption.height,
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
    let warning = sync_native_overlay_preferences(&app, state.inner())?;
    set_overlay_visible(&app, true)?;
    let snapshot = update_state(state.inner(), |overlay| {
        overlay.show(reason);
        overlay.set_last_error(warning);
    })?;
    Ok(emit_overlay_snapshot_best_effort(
        &app,
        state.inner(),
        snapshot,
    )?)
}

#[tauri::command]
pub fn overlay_hide(
    app: AppHandle,
    state: State<'_, OverlayState>,
    reason: OverlayReason,
) -> Result<OverlaySnapshot, String> {
    set_overlay_visible(&app, false)?;
    let snapshot = update_state(state.inner(), |overlay| overlay.hide(reason))?;
    Ok(emit_overlay_snapshot_best_effort(
        &app,
        state.inner(),
        snapshot,
    )?)
}

#[tauri::command]
pub fn overlay_set_click_through(
    app: AppHandle,
    state: State<'_, OverlayState>,
    enabled: bool,
) -> Result<OverlaySnapshot, String> {
    caption_window(&app)?
        .set_ignore_cursor_events(enabled)
        .map_err(|error| format!("Failed to update caption click-through: {error}"))?;

    let snapshot = update_state(state.inner(), |overlay| overlay.set_click_through(enabled))?;
    Ok(emit_overlay_snapshot_best_effort(
        &app,
        state.inner(),
        snapshot,
    )?)
}

#[tauri::command]
pub fn overlay_set_always_on_top(
    app: AppHandle,
    state: State<'_, OverlayState>,
    enabled: bool,
) -> Result<OverlaySnapshot, String> {
    let warning = apply_always_on_top(&app, enabled)?;
    let snapshot = update_state(state.inner(), |overlay| {
        overlay.set_always_on_top(enabled);
        overlay.set_last_error(warning);
    })?;
    Ok(emit_overlay_snapshot_best_effort(
        &app,
        state.inner(),
        snapshot,
    )?)
}

#[tauri::command]
pub fn overlay_sync_rail_bounds(
    app: AppHandle,
    state: State<'_, OverlayState>,
    bounds: OverlayBounds,
) -> Result<OverlaySnapshot, String> {
    let rail_bounds = rail_bounds_for(&bounds, CAPTION_RAIL_WIDTH);
    let rail_window = rail_window(&app)?;
    rail_window
        .set_position(PhysicalPosition::new(rail_bounds.x, rail_bounds.y))
        .map_err(|error| format!("Failed to move caption rail window: {error}"))?;
    rail_window
        .set_size(PhysicalSize::new(rail_bounds.width, rail_bounds.height))
        .map_err(|error| format!("Failed to resize caption rail window: {error}"))?;

    let snapshot = update_state(state.inner(), |overlay| overlay.sync_rail_bounds(bounds))?;
    Ok(emit_overlay_snapshot_best_effort(
        &app,
        state.inner(),
        snapshot,
    )?)
}

pub fn handle_engine_started(app: &AppHandle, state: &OverlayState) -> Result<(), String> {
    let warning = sync_native_overlay_preferences(app, state)?;
    let visible = update_state(state, OverlayRuntimeState::record_engine_started)?.visible;

    let native_result = if visible {
        set_overlay_visible(app, true)
    } else {
        set_overlay_visible(app, false)
    };

    let native_result = match (warning, native_result) {
        (Some(warning), Ok(())) => Err(warning),
        (Some(warning), Err(error)) => Err(format!("{error}; {warning}")),
        (None, result) => result,
    };

    let snapshot = apply_runtime_effect(state, |_| {}, native_result)?;
    let _ = emit_overlay_snapshot_best_effort(app, state, snapshot);

    Ok(())
}

pub fn handle_engine_stopped(app: &AppHandle, state: &OverlayState) -> Result<(), String> {
    update_state(state, OverlayRuntimeState::record_engine_stopped)?;
    let snapshot = apply_runtime_effect(state, |_| {}, set_overlay_visible(app, false))?;
    let _ = emit_overlay_snapshot_best_effort(app, state, snapshot);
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

fn update_state(
    state: &OverlayState,
    update: impl FnOnce(&mut OverlayRuntimeState),
) -> Result<OverlaySnapshot, String> {
    let mut overlay = lock_overlay_state(state)?;
    update(&mut overlay);
    Ok(overlay.snapshot())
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

fn set_overlay_visible(app: &AppHandle, visible: bool) -> Result<(), String> {
    let caption = caption_window(app)?;
    let rail = rail_window(app)?;
    let caption_was_visible = caption
        .is_visible()
        .map_err(|error| format!("Failed to read caption visibility: {error}"))?;
    let rail_was_visible = rail
        .is_visible()
        .map_err(|error| format!("Failed to read caption rail visibility: {error}"))?;

    apply_pair_change(
        || set_window_visible(&caption, visible),
        || set_window_visible(&rail, visible),
        || set_window_visible(&caption, caption_was_visible),
        || set_window_visible(&rail, rail_was_visible),
    )?;

    Ok(())
}

fn apply_always_on_top(app: &AppHandle, enabled: bool) -> Result<Option<String>, String> {
    let caption = caption_window(app)?;
    let rail = rail_window(app)?;
    let caption_was_always_on_top = caption
        .is_always_on_top()
        .map_err(|error| format!("Failed to read caption always-on-top: {error}"))?;
    let rail_was_always_on_top = rail
        .is_always_on_top()
        .map_err(|error| format!("Failed to read caption rail always-on-top: {error}"))?;
    let warnings = std::cell::RefCell::new(Vec::new());

    apply_pair_change(
        || apply_window_always_on_top(&caption, enabled, &warnings),
        || apply_window_always_on_top(&rail, enabled, &warnings),
        || {
            apply_window_always_on_top(
                &caption,
                caption_was_always_on_top,
                &std::cell::RefCell::new(Vec::new()),
            )
        },
        || {
            apply_window_always_on_top(
                &rail,
                rail_was_always_on_top,
                &std::cell::RefCell::new(Vec::new()),
            )
        },
    )?;

    Ok(warnings.into_inner().into_iter().next())
}

fn apply_pair_change(
    apply_first: impl FnOnce() -> Result<(), String>,
    apply_second: impl FnOnce() -> Result<(), String>,
    rollback_first: impl FnOnce() -> Result<(), String>,
    rollback_second: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    apply_first()?;

    if let Err(error) = apply_second() {
        let rollback_second_error = rollback_second().err();
        let rollback_first_error = rollback_first().err();

        return Err(match (rollback_second_error, rollback_first_error) {
            (Some(second), Some(first)) => {
                format!("{error}; rollback failed: {second}; rollback failed: {first}")
            }
            (Some(rollback), None) | (None, Some(rollback)) => {
                format!("{error}; rollback failed: {rollback}")
            }
            (None, None) => error,
        });
    }

    Ok(())
}

fn set_window_visible(window: &tauri::WebviewWindow, visible: bool) -> Result<(), String> {
    if visible {
        window
            .show()
            .map_err(|error| {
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

fn sync_native_overlay_preferences(
    app: &AppHandle,
    state: &OverlayState,
) -> Result<Option<String>, String> {
    let (always_on_top, click_through) = {
        let overlay = lock_overlay_state(state)?;
        (overlay.always_on_top, overlay.click_through)
    };

    let warning = apply_always_on_top(app, always_on_top)?;
    caption_window(app)?
        .set_ignore_cursor_events(click_through)
        .map_err(|error| format!("Failed to update caption click-through: {error}"))?;

    Ok(warning)
}

fn caption_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("caption")
        .ok_or("Caption window not found".to_string())
}

fn rail_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("caption-rail")
        .ok_or("Caption rail window not found".to_string())
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::{
        apply_pair_change, apply_runtime_effect, format_engine_overlay_follow_up_error,
        rail_bounds_for, OverlayBounds, OverlayReason, OverlayRuntimeState,
    };

    #[test]
    fn rail_bounds_attach_outside_caption_even_when_caption_is_narrow() {
        let caption = OverlayBounds {
            x: 120,
            y: 48,
            width: 30,
            height: 150,
        };

        let rail = rail_bounds_for(&caption, 40);

        assert_eq!(rail.x, 150);
        assert_eq!(rail.width, 40);
        assert_eq!(rail.height, 150);
    }

    #[test]
    fn pair_change_rolls_back_first_mutation_when_second_fails() {
        let caption_visible = std::cell::Cell::new(false);
        let rail_visible = std::cell::Cell::new(false);

        let result = apply_pair_change(
            || {
                caption_visible.set(true);
                Ok(())
            },
            || {
                rail_visible.set(true);
                Err("rail failed".to_string())
            },
            || {
                caption_visible.set(false);
                Ok(())
            },
            || {
                rail_visible.set(false);
                Ok(())
            },
        );

        assert_eq!(result, Err("rail failed".to_string()));
        assert!(!caption_visible.get());
        assert!(!rail_visible.get());
    }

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
            format_engine_overlay_follow_up_error("start", "caption rail window not found"),
            "Overlay sync failed during engine start: caption rail window not found"
        );
    }

    #[test]
    fn rail_bounds_align_to_right_edge_of_caption_bounds() {
        let caption = OverlayBounds {
            x: 120,
            y: 48,
            width: 800,
            height: 150,
        };

        let rail = rail_bounds_for(&caption, 40);

        assert_eq!(
            rail,
            OverlayBounds {
                x: 920,
                y: 48,
                width: 40,
                height: 150,
            }
        );
    }

    #[test]
    fn sync_rail_bounds_updates_caption_and_rail_bounds_together() {
        let mut state = OverlayRuntimeState::default();
        let bounds = OverlayBounds {
            x: 320,
            y: 60,
            width: 640,
            height: 160,
        };

        state.sync_rail_bounds(bounds.clone());

        let snapshot = state.snapshot();
        assert_eq!(snapshot.caption_bounds, Some(bounds.clone()));
        assert_eq!(
            snapshot.caption_rail_bounds,
            Some(rail_bounds_for(&bounds, 40))
        );
        assert_eq!(
            snapshot.last_action.as_deref(),
            Some("overlay_sync_rail_bounds")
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
        assert!(default_snapshot.caption_bounds.is_none());
        assert!(default_snapshot.caption_rail_bounds.is_none());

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
        assert!(snapshot.engine_running);
        assert!(!snapshot.visible);
        assert!(snapshot.manual_hidden_this_run);
        assert!(!snapshot.fullscreen_assist_active);
        assert!(snapshot.caption_bounds.is_none());
        assert!(snapshot.caption_rail_bounds.is_none());
        assert_eq!(
            snapshot.last_action.as_deref(),
            Some("overlay_hide:engine_start")
        );
    }

    #[test]
    fn engine_stop_clears_manual_hidden_and_hides_overlay() {
        let mut state = OverlayRuntimeState::default();
        state.record_engine_started();
        state.hide(OverlayReason::User);
        state.hide(OverlayReason::EngineStop);

        let hidden_snapshot = state.snapshot();
        assert!(hidden_snapshot.engine_running);
        assert!(!hidden_snapshot.visible);
        assert!(!hidden_snapshot.manual_hidden_this_run);
        assert_eq!(
            hidden_snapshot.last_action.as_deref(),
            Some("overlay_hide:engine_stop")
        );

        state.record_engine_stopped();

        let snapshot = state.snapshot();
        assert!(!snapshot.engine_running);
        assert!(!snapshot.visible);
        assert!(!snapshot.manual_hidden_this_run);
        assert!(!snapshot.fullscreen_assist_active);
        assert!(snapshot.caption_bounds.is_none());
        assert!(snapshot.caption_rail_bounds.is_none());
        assert_eq!(snapshot.last_action.as_deref(), Some("engine_stopped"));
    }
}
