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

/// Represents an obstacle in the game.
#[derive(Debug, Clone, Copy)]
pub struct Obstacle {
    /// The X coordinate of the obstacle.
    pub x: f32,
    /// The Y coordinate of the obstacle.
    pub y: f32,
}

/// The main application state.
///
/// Holds the player's coordinates, velocity, game state, and obstacles.
#[derive(Debug)]
pub struct App {
    /// Indicates whether the game loop should continue running.
    pub is_running: bool,
    /// Indicates whether the game is over.
    pub game_over: bool,
    /// The player's current score.
    pub score: u32,
    /// The player's X coordinate (fixed).
    pub x: f32,
    /// The player's Y coordinate.
    pub y: f32,
    /// The player's vertical velocity.
    pub velocity_y: f32,
    /// The Y coordinate of the ground.
    pub ground_y: f32,
    /// The list of active obstacles.
    pub obstacles: Vec<Obstacle>,
    /// Ticks since the last obstacle was spawned.
    pub ticks_since_spawn: u32,
    /// The width of the terminal (used for spawning obstacles).
    pub terminal_width: u16,
    /// The height of the terminal (used for ground calculation).
    pub terminal_height: u16,
}

impl Default for App {
    fn default() -> Self {
        Self {
            is_running: true,
            game_over: false,
            score: 0,
            x: 10.0, // Fixed X position
            y: 0.0,  // Will be set based on terminal height
            velocity_y: 0.0,
            ground_y: 0.0, // Will be set based on terminal height
            obstacles: Vec::new(),
            ticks_since_spawn: 0,
            terminal_width: 80, // Default, will be updated
            terminal_height: 24, // Default, will be updated
        }
    }
}

impl App {
    /// Creates a new instance of the application with default state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the terminal dimensions and adjusts ground/player position if needed.
    pub fn update_dimensions(&mut self, width: u16, height: u16) {
        self.terminal_width = width;
        self.terminal_height = height;
        
        // Ground is near the bottom of the screen
        let new_ground_y = f32::from(height.saturating_sub(3));
        
        // If the ground moved, or if this is the first setup, adjust player Y
        if (self.ground_y - new_ground_y).abs() > f32::EPSILON {
            // If player was on the ground, keep them on the ground
            if (self.y - self.ground_y).abs() < f32::EPSILON || self.ground_y == 0.0 {
                self.y = new_ground_y;
            }
            self.ground_y = new_ground_y;
        }
    }

    /// Handles terminal events, such as key presses.
    ///
    /// Returns `true` if an event was handled, `false` if it timed out.
    ///
    /// # Errors
    ///
    /// Returns an [`AppError`] if reading the event fails.
    pub fn handle_events(&mut self, timeout: Duration) -> AppResult<bool> {
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                self.handle_key_event(key);
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Processes a single key event.
    fn handle_key_event(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.is_running = false,
            KeyCode::Char('r') | KeyCode::Char('R') => {
                if self.game_over {
                    self.reset();
                }
            }
            KeyCode::Up | KeyCode::Char(' ') => {
                if !self.game_over && (self.y - self.ground_y).abs() < f32::EPSILON {
                    // Jump!
                    self.velocity_y = -1.5;
                }
            }
            _ => {}
        }
    }

    /// Resets the game state for a new run.
    fn reset(&mut self) {
        self.game_over = false;
        self.score = 0;
        self.y = self.ground_y;
        self.velocity_y = 0.0;
        self.obstacles.clear();
        self.ticks_since_spawn = 0;
    }

    /// Advances the game state by one tick.
    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }

        self.score += 1;

        // Apply gravity
        self.velocity_y += 0.1; // Gravity constant
        self.y += self.velocity_y;

        // Floor collision
        if self.y >= self.ground_y {
            self.y = self.ground_y;
            self.velocity_y = 0.0;
        }

        // Move obstacles
        let speed = 1.0;
        for obs in &mut self.obstacles {
            obs.x -= speed;
        }

        // Remove off-screen obstacles
        self.obstacles.retain(|obs| obs.x > 0.0);

        // Spawn new obstacles
        self.ticks_since_spawn += 1;
        // Spawn roughly every 40 ticks (adjust for difficulty)
        if self.ticks_since_spawn > 40 {
            self.obstacles.push(Obstacle {
                x: f32::from(self.terminal_width.saturating_sub(2)),
                y: self.ground_y,
            });
            self.ticks_since_spawn = 0;
        }

        // Check collisions
        let player_rect = (self.x, self.y, 1.0, 1.0); // x, y, width, height
        for obs in &self.obstacles {
            let obs_rect = (obs.x, obs.y, 1.0, 1.0);
            if check_collision(player_rect, obs_rect) {
                self.game_over = true;
                break;
            }
        }
    }
}

/// Simple AABB collision detection.
fn check_collision(rect1: (f32, f32, f32, f32), rect2: (f32, f32, f32, f32)) -> bool {
    let (x1, y1, w1, h1) = rect1;
    let (x2, y2, w2, h2) = rect2;

    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}
