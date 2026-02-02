use crate::clipboard::ClipboardItem;
use serde::{Deserialize, Serialize};
use tauri::State;
use std::sync::Mutex;

pub struct ClipboardState {
  pub history: Mutex<Vec<ClipboardItem>>,
  pub max_items: usize,
}

impl Default for ClipboardState {
  fn default() -> Self {
    Self {
      history: Mutex::new(Vec::new()),
      max_items: 100,
    }
  }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ClipboardResponse {
  pub success: bool,
  pub message: String,
  pub data: Option<Vec<ClipboardItem>>,
}

#[tauri::command]
pub async fn get_clipboard_history(
  state: State<'_, ClipboardState>,
) -> Result<Vec<ClipboardItem>, String> {
  let history = state.history.lock().map_err(|e| e.to_string())?;
  Ok(history.clone())
}

#[tauri::command]
pub async fn add_clipboard_item(
  content: String,
  state: State<'_, ClipboardState>,
) -> Result<ClipboardItem, String> {
  let mut history = state.history.lock().map_err(|e| e.to_string())?;

  // Check if this content already exists (avoid duplicates)
  if let Some(pos) = history.iter().position(|item| item.content == content) {
    // Move existing item to the front
    let item = history.remove(pos);
    history.insert(0, item.clone());
    return Ok(item);
  }

  let item = ClipboardItem::new(content);
  history.insert(0, item.clone());

  // Trim history if it exceeds max items
  if history.len() > state.max_items {
    history.truncate(state.max_items);
  }

  Ok(item)
}

#[tauri::command]
pub async fn delete_clipboard_item(
  id: String,
  state: State<'_, ClipboardState>,
) -> Result<bool, String> {
  let mut history = state.history.lock().map_err(|e| e.to_string())?;

  if let Some(pos) = history.iter().position(|item| item.id == id) {
    history.remove(pos);
    return Ok(true);
  }

  Ok(false)
}

#[tauri::command]
pub async fn clear_history(
  state: State<'_, ClipboardState>,
) -> Result<bool, String> {
  let mut history = state.history.lock().map_err(|e| e.to_string())?;
  history.clear();
  Ok(true)
}

#[tauri::command]
pub async fn copy_to_clipboard(
  content: String,
  app_handle: tauri::AppHandle,
) -> Result<bool, String> {
  use tauri_plugin_clipboard_manager::ClipboardExt;

  app_handle
    .clipboard()
    .write_text(content)
    .map_err(|e| e.to_string())?;

  Ok(true)
}

#[tauri::command]
pub async fn search_history(
  query: String,
  state: State<'_, ClipboardState>,
) -> Result<Vec<ClipboardItem>, String> {
  let history = state.history.lock().map_err(|e| e.to_string())?;
  let query_lower = query.to_lowercase();

  let results: Vec<ClipboardItem> = history
    .iter()
    .filter(|item| item.content.to_lowercase().contains(&query_lower))
    .cloned()
    .collect();

  Ok(results)
}

#[tauri::command]
pub async fn paste_from_clipboard(
  content: String,
  app_handle: tauri::AppHandle,
) -> Result<bool, String> {
  use tauri_plugin_clipboard_manager::ClipboardExt;

  // First, copy content to clipboard
  app_handle
    .clipboard()
    .write_text(content)
    .map_err(|e| e.to_string())?;

  // Run keyboard simulation on main thread (required by macOS)
  app_handle
    .run_on_main_thread(move || {
      use enigo::{Enigo, Keyboard, Settings};
      use enigo::Key;
      use std::thread;
      use std::time::Duration;

      // Small delay to ensure clipboard is updated
      thread::sleep(Duration::from_millis(50));

      // Simulate Cmd+V (paste)
      if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
        #[cfg(target_os = "macos")]
        {
          let _ = enigo.key(Key::Meta, enigo::Direction::Press);
          let _ = enigo.key(Key::Unicode('v'), enigo::Direction::Click);
          let _ = enigo.key(Key::Meta, enigo::Direction::Release);
        }

        #[cfg(target_os = "windows")]
        {
          let _ = enigo.key(Key::Control, enigo::Direction::Press);
          let _ = enigo.key(Key::Unicode('v'), enigo::Direction::Click);
          let _ = enigo.key(Key::Control, enigo::Direction::Release);
        }

        #[cfg(target_os = "linux")]
        {
          let _ = enigo.key(Key::Control, enigo::Direction::Press);
          let _ = enigo.key(Key::Unicode('v'), enigo::Direction::Click);
          let _ = enigo.key(Key::Control, enigo::Direction::Release);
        }
      }
    })
    .map_err(|e| e.to_string())?;

  Ok(true)
}
