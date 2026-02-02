use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
  pub id: String,
  pub content: String,
  pub content_type: String,
  pub created_at: DateTime<Utc>,
  pub is_favorite: bool,
}

impl ClipboardItem {
  pub fn new(content: String) -> Self {
    Self {
      id: uuid::Uuid::new_v4().to_string(),
      content,
      content_type: "text".to_string(),
      created_at: Utc::now(),
      is_favorite: false,
    }
  }
}
