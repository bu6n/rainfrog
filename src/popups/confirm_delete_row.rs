use crossterm::event::KeyCode;

use super::{PopUp, PopUpPayload};

#[derive(Debug)]
pub struct ConfirmDeleteRow {
  query: String,
}

impl ConfirmDeleteRow {
  pub fn new(query: String) -> Self {
    Self { query }
  }
}

impl PopUp for ConfirmDeleteRow {
  fn handle_key_events(
    &mut self,
    key: crossterm::event::KeyEvent,
    _app_state: &mut crate::app::AppState,
  ) -> color_eyre::eyre::Result<Option<PopUpPayload>> {
    match key.code {
      KeyCode::Char('Y') => Ok(Some(PopUpPayload::ConfirmDeleteRow(self.query.clone()))),
      KeyCode::Char('N') | KeyCode::Esc => Ok(Some(PopUpPayload::Cancel)),
      _ => Ok(None),
    }
  }

  fn get_cta_text(&self, _app_state: &crate::app::AppState) -> String {
    format!("Delete this row?\n\n{}", self.query)
  }

  fn get_actions_text(&self, _app_state: &crate::app::AppState) -> String {
    "[Y]es to confirm | [N]o to cancel".to_string()
  }
}
