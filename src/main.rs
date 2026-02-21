//! Main entry point for the "Fiona" terminal game.
//!
//! Handles terminal setup, the main game loop, and graceful teardown.

mod app;
mod ui;

use app::App;
use color_eyre::Result;
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::{self, stdout};

/// The main entry point of the application.
///
/// # Errors
///
/// Returns an error if terminal setup, rendering, or teardown fails.
fn main() -> Result<()> {
    // Initialize error handling
    color_eyre::install()?;

    // 1. Setup the terminal
    // Enable raw mode to read key presses directly without waiting for Enter
    enable_raw_mode()?;
    // Enter the alternate screen to avoid overwriting the user's terminal history
    stdout().execute(EnterAlternateScreen)?;
    
    // Initialize the ratatui terminal with the crossterm backend
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // 2. Initialize application state
    let mut app = App::new();

    // 3. Run the main game loop
    let run_result = run_game_loop(&mut terminal, &mut app);

    // 4. Teardown the terminal (ensure this runs even if the game loop errors)
    // Leave the alternate screen and disable raw mode to restore normal terminal behavior
    stdout().execute(LeaveAlternateScreen)?;
    disable_raw_mode()?;

    // Return the result of the game loop
    run_result?;

    Ok(())
}

/// Runs the main game loop.
///
/// Continuously draws the UI and handles events until the application
/// is marked to stop running.
fn run_game_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    let tick_rate = std::time::Duration::from_millis(32); // ~30 FPS

    while app.is_running {
        // Update terminal dimensions in app state
        let size = terminal.size()?;
        app.update_dimensions(size.width, size.height);

        // Draw the UI
        terminal.draw(|frame| ui::render(frame, app))?;

        // Handle input events with a timeout
        let event_handled = app.handle_events(tick_rate)?;
        
        // If no event was handled (timeout occurred), tick the game state
        if !event_handled {
            app.tick();
        }
    }
    Ok(())
}
