use tauri::tray::TrayIconBuilder;
use tauri::Manager;
use tauri::Emitter;
use tauri::menu::MenuBuilder;
use tauri::menu::MenuItemBuilder;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use rdev::{listen, Event, EventType, Key};

mod clipboard;
mod commands;

use commands::ClipboardState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  // Track modifier key states globally
  let cmd_held = Arc::new(AtomicBool::new(false));
  let shift_held = Arc::new(AtomicBool::new(false));
  let overlay_visible = Arc::new(AtomicBool::new(false));

  // Clone for the keyboard listener thread
  let cmd_held_listener = cmd_held.clone();
  let shift_held_listener = shift_held.clone();
  let overlay_visible_listener = overlay_visible.clone();

  // We'll set this once we have the app handle
  let paste_sender: Arc<std::sync::Mutex<Option<std::sync::mpsc::Sender<()>>>> =
    Arc::new(std::sync::Mutex::new(None));
  let paste_sender_listener = paste_sender.clone();

  // Start global keyboard listener in a separate thread
  std::thread::spawn(move || {
    let callback = move |event: Event| {
      match event.event_type {
        EventType::KeyPress(key) => {
          match key {
            Key::MetaLeft | Key::MetaRight => {
              cmd_held_listener.store(true, Ordering::SeqCst);
            }
            Key::ShiftLeft | Key::ShiftRight => {
              shift_held_listener.store(true, Ordering::SeqCst);
            }
            _ => {}
          }
        }
        EventType::KeyRelease(key) => {
          match key {
            Key::MetaLeft | Key::MetaRight => {
              cmd_held_listener.store(false, Ordering::SeqCst);
              // Check if we should paste
              if overlay_visible_listener.load(Ordering::SeqCst) {
                // Cmd released while overlay visible - trigger paste
                if let Some(sender) = paste_sender_listener.lock().unwrap().as_ref() {
                  let _ = sender.send(());
                }
              }
            }
            Key::ShiftLeft | Key::ShiftRight => {
              shift_held_listener.store(false, Ordering::SeqCst);
              // Check if we should paste
              if overlay_visible_listener.load(Ordering::SeqCst)
                && !cmd_held_listener.load(Ordering::SeqCst)
              {
                // Shift released and Cmd not held while overlay visible - trigger paste
                if let Some(sender) = paste_sender_listener.lock().unwrap().as_ref() {
                  let _ = sender.send(());
                }
              }
            }
            _ => {}
          }
        }
        _ => {}
      }
    };

    // This blocks, so it runs forever in this thread
    if let Err(error) = listen(callback) {
      eprintln!("Error listening to keyboard events: {:?}", error);
    }
  });

  tauri::Builder::default()
    .manage(ClipboardState::default())
    .plugin(tauri_plugin_clipboard_manager::init())
    .plugin(tauri_plugin_sql::Builder::default().build())
    .plugin(tauri_plugin_autostart::init(
      tauri_plugin_autostart::MacosLauncher::LaunchAgent,
      Some(vec!["--hidden"]),
    ))
    .setup(move |app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      // Set up paste channel
      let (tx, rx) = std::sync::mpsc::channel::<()>();
      *paste_sender.lock().unwrap() = Some(tx);

      // Clone for paste listener thread
      let app_handle_paste = app.handle().clone();
      let overlay_visible_paste = overlay_visible.clone();

      // Thread to handle paste signals
      std::thread::spawn(move || {
        while let Ok(()) = rx.recv() {
          if overlay_visible_paste.load(Ordering::SeqCst) {
            if let Some(window) = app_handle_paste.get_webview_window("main") {
              let _ = window.emit("paste-selected", ());
            }
            overlay_visible_paste.store(false, Ordering::SeqCst);
          }
        }
      });

      // Register global shortcut Cmd+Shift+V
      let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyV);
      let app_handle = app.handle().clone();
      let overlay_visible_shortcut = overlay_visible.clone();

      app.handle().plugin(
        tauri_plugin_global_shortcut::Builder::new()
          .with_handler(move |_app, _shortcut, event| {
            if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
              if let Some(window) = app_handle.get_webview_window("main") {
                if window.is_visible().unwrap_or(false) {
                  // Window already visible, cycle to next item
                  let _ = window.emit("cycle-selection", ());
                } else {
                  // Show overlay without stealing focus
                  let _ = window.emit("reset-selection", ());
                  let _ = window.show();
                  overlay_visible_shortcut.store(true, Ordering::SeqCst);
                }
              }
            }
            // Don't handle Released - we detect modifier release via rdev
          })
          .build(),
      )?;

      app.global_shortcut().register(shortcut)?;

      let show_item = MenuItemBuilder::with_id("show", "Show Clippy").build(app)?;
      let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
      let menu = MenuBuilder::new(app)
        .item(&show_item)
        .separator()
        .item(&quit_item)
        .build()?;

      let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
          match event.id().as_ref() {
            "show" => {
              if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
              }
            }
            "quit" => {
              app.exit(0);
            }
            _ => {}
          }
        })
        .on_tray_icon_event(|tray, event| {
          if let tauri::tray::TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Left,
            button_state: tauri::tray::MouseButtonState::Up,
            ..
          } = event
          {
            let app = tray.app_handle();
            if let Some(window) = app.get_webview_window("main") {
              if window.is_visible().unwrap_or(false) {
                let _ = window.hide();
              } else {
                let _ = window.show();
                let _ = window.set_focus();
              }
            }
          }
        })
        .build(app)?;

      // Handle window close event - hide instead of quit
      let overlay_visible_close = overlay_visible.clone();
      if let Some(window) = app.get_webview_window("main") {
        let window_clone = window.clone();
        window.on_window_event(move |event| {
          if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = window_clone.hide();
            overlay_visible_close.store(false, Ordering::SeqCst);
          }
        });
      }

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      commands::get_clipboard_history,
      commands::add_clipboard_item,
      commands::delete_clipboard_item,
      commands::clear_history,
      commands::copy_to_clipboard,
      commands::search_history,
      commands::paste_from_clipboard,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
