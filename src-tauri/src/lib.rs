pub mod app_shell;
pub mod audio;
pub mod engines;
pub mod hotkey;
pub mod output;
pub mod pipeline;
pub mod platform_macos;
pub mod prompts;
pub mod settings;
pub mod storage;

use tauri::image::Image;
use tauri::tray::TrayIconBuilder;
use tauri::{Listener, Manager};

use app_shell::commands;
use app_shell::tray;
use app_shell::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            // Vowel lives in the menu bar; closing the window hides it instead
            // of tearing down the webview so the tray can reopen it later.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .setup(|app| {
            // Run as a menu-bar accessory: no Dock icon, no app-switcher entry.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to get app data dir: {}", e))?;

            let state = AppState::load(app_data_dir).map_err(|e| format!("{}", e))?;
            let settings = state.settings.lock().unwrap().clone();

            app.manage(state);

            let menu = tray::build_tray_menu(app.handle(), &settings)?;

            let _tray = TrayIconBuilder::with_id("vowel-tray")
                .icon(
                    Image::from_bytes(include_bytes!("../icons/tray-icon.png"))
                        .unwrap_or_else(|_| app.default_window_icon().unwrap().clone()),
                )
                .tooltip("Vowel — Ready")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    id if id == "microphone:auto" => {
                        let _ = tray::set_microphone_device(app, None);
                    }
                    id if id.starts_with("microphone:device:") => {
                        if let Some(index) = id
                            .strip_prefix("microphone:device:")
                            .and_then(|s| s.parse::<usize>().ok())
                        {
                            if let Ok(devices) = audio::input_devices() {
                                if let Some(device) = devices.get(index) {
                                    let _ =
                                        tray::set_microphone_device(app, Some(device.name.clone()));
                                }
                            }
                        }
                    }
                    _ => {}
                })
                .build(app)?;

            // Park the status overlay along the bottom-centre of the primary
            // display so hotkey-driven requests always show on-screen feedback.
            app_shell::reset_overlay_pill(app.handle());

            // The overlay fallback card talks back through events: Copy puts the
            // unpasted result on the clipboard, Dismiss closes the card.
            {
                let handle = app.handle().clone();
                app.listen("overlay-copy", move |_| {
                    app_shell::copy_overlay_result(&handle);
                });
            }
            {
                let handle = app.handle().clone();
                app.listen("overlay-dismiss", move |_| {
                    app_shell::dismiss_overlay_result(&handle);
                });
            }
            // The overlay's recording controls: Submit runs the active
            // recording through the pipeline, Cancel discards it.
            {
                let handle = app.handle().clone();
                app.listen("overlay-submit", move |_| {
                    app_shell::submit_overlay_recording(&handle);
                });
            }
            {
                let handle = app.handle().clone();
                app.listen("overlay-cancel", move |_| {
                    app_shell::cancel_overlay_recording(&handle);
                });
            }

            // Every hotkey — modifier-only combos like `fn` and keyed combos
            // alike — is detected by this native keyboard event tap.
            hotkey::event_tap::spawn(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_state,
            commands::save_settings,
            commands::start_test_dictation,
            commands::finish_and_process,
            commands::cancel_test_dictation,
            commands::check_permissions,
            commands::open_permission_settings,
            commands::list_audio_input_devices,
            commands::register_shortcuts_command,
            commands::validate_api_key,
            commands::set_api_key,
            commands::get_api_key_status,
            commands::delete_api_key,
            commands::get_history,
            commands::clear_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
