pub mod auto_route;
pub mod commands;
pub mod discord;
pub mod error;
pub mod models;
pub mod proton;
pub mod storage;
pub mod wiresock;

use commands::AppState;
use tauri::{
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    LogicalSize, Manager, PhysicalPosition, Position, Size, WindowEvent,
};

const TRAY_POPUP_GAP: i32 = 12;

fn toggle_tray_popup(app: &tauri::AppHandle, cursor: PhysicalPosition<f64>) {
    let Some(tray_win) = app.get_webview_window("tray-menu") else {
        return;
    };

    if tray_win.is_visible().unwrap_or(false) {
        let _ = tray_win.hide();
        return;
    }

    let win_size = tray_win
        .outer_size()
        .unwrap_or_else(|_| tauri::PhysicalSize::new(288, 318));
    let w = win_size.width as i32;
    let h = win_size.height as i32;

    let cursor_x = cursor.x.round() as i32;
    let cursor_y = cursor.y.round() as i32;
    let mut x = cursor_x - (w / 2);

    // Abre para o lado com mais espaco: acima do icone (barra embaixo) ou
    // abaixo dele (barra no topo/lateral). Sem monitor, mantem acima.
    let mut y = cursor_y - h - TRAY_POPUP_GAP;

    if let Ok(Some(monitor)) = app.monitor_from_point(cursor.x, cursor.y) {
        let area = monitor.work_area();
        let above = cursor_y - area.position.y;
        let below = area.position.y + area.size.height as i32 - cursor_y;
        if above < h + TRAY_POPUP_GAP && below > above {
            y = cursor_y + TRAY_POPUP_GAP;
        }

        let min_x = area.position.x + 8;
        let max_x = area.position.x + area.size.width as i32 - w - 8;
        let min_y = area.position.y + 8;
        let max_y = area.position.y + area.size.height as i32 - h - 8;

        x = x.clamp(min_x, max_x.max(min_x));
        y = y.clamp(min_y, max_y.max(min_y));
    }

    let _ = tray_win.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    let _ = tray_win.show();
    let _ = tray_win.unminimize();
    let _ = tray_win.set_focus();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState::init().expect("Falha ao inicializar estado do GuihzzyLiveBypass");
    let start_minimized = std::env::args().any(|a| a == "--minimized");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(app_state)
        .setup(move |app| {
            let mut tray_builder = TrayIconBuilder::new()
                .tooltip("GuihzzyLiveBypass — Discord GoLive")
                // O menu e uma janela propria (tray-menu); nada de menu nativo.
                .show_menu_on_left_click(false)
                .show_menu_on_right_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button,
                        button_state: MouseButtonState::Up,
                        position,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        match button {
                            MouseButton::Left => {
                                if let Some(popup) = app.get_webview_window("tray-menu") {
                                    let _ = popup.hide();
                                }
                                if let Some(win) = app.get_webview_window("main") {
                                    let _ = win.show();
                                    let _ = win.unminimize();
                                    let _ = win.set_focus();
                                }
                            }
                            MouseButton::Right => {
                                toggle_tray_popup(app, position);
                            }
                            _ => {}
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            if let Some(win) = app.get_webview_window("main") {
                let state = app.state::<AppState>();
                let compact = tauri::async_runtime::block_on(async {
                    state.settings.read().await.compact_window
                });
                if compact {
                    let _ = win.set_size(Size::Logical(LogicalSize::new(430.0, 690.0)));
                    let _ = win.set_resizable(false);
                }
                if start_minimized {
                    let _ = win.hide();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let _ = window.hide();
            }
            ("tray-menu", WindowEvent::Focused(false)) => {
                let _ = window.hide();
            }
            ("tray-menu", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_state,
            commands::get_tray_state,
            commands::show_main_window,
            commands::quit_app,
            commands::proton_login,
            commands::open_proton_captcha_window,
            commands::proton_submit_2fa,
            commands::proton_logout,
            commands::refresh_proton_plan,
            commands::optimize_proton_routes,
            commands::cancel_route_optimization,
            commands::inspect_conf_file,
            commands::clear_conf_file,
            commands::start_bypass,
            commands::stop_bypass,
            commands::panic_restore_internet,
            commands::install_wiresock,
            commands::refresh_system_status,
            commands::save_app_settings,
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao executar GuihzzyLiveBypass");
}
