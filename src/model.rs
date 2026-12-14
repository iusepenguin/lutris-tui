// src/model.rs

/// Represents a game entry in the TUI.
#[derive(Debug, Clone)]
pub struct Game {
    #[allow(dead_code)]
    pub id: String,
    pub title: String,
    pub launch_args: Vec<String>,
}
