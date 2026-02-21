//! Application state management.
//!
//! This module contains the core game state and logic for "Fiona".

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::time::Duration;

/// Errors that can occur during application execution.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// I/O error occurred.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Standard Result type for application operations.
pub type AppResult<T> = Result<T, AppError>;

/// The main application state.
///
/// Holds the player's coordinates and the running state of the game.
#[derive(Debug)]
pub struct App {
    /// Indicates whether the game loop should continue running.
    pub is_running: bool,
    /// The player's X coordinate.
    pub x: u16,
    /// The player's Y coordinate.
    pub y: u16,
}

impl Default for App {
    fn default() -> Self {
        Self {
            is_running: true,
            x: 10, // Starting X position
            y: 10, // Starting Y position
        }
    }
}

impl App {
    /// Creates a new instance of the application with default state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Handles terminal events, such as key presses.
    ///
    /// # Errors
    ///
    /// Returns an [`AppError`] if reading the event fails.
    pub fn handle_events(&mut self) -> AppResult<()> {
        // Poll for an event with a small timeout to keep the loop non-blocking
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                self.handle_key_event(key);
            }
        }
        Ok(())
    }

    /// Processes a single key event.
    fn handle_key_event(&mut self, key: KeyEvent) {
        // We only care about key presses, not releases
        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            // Quit the game
            KeyCode::Char('q') | KeyCode::Char('Q') => self.is_running = false,
            // Movement
            KeyCode::Up => self.y = self.y.saturating_sub(1),
            KeyCode::Down => self.y = self.y.saturating_add(1),
            KeyCode::Left => self.x = self.x.saturating_sub(1),
            KeyCode::Right => self.x = self.x.saturating_add(1),
            _ => {}
        }
    }
}
