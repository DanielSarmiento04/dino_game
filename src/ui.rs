//! User interface rendering.
//!
//! This module handles drawing the game state to the terminal using `ratatui`.

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

/// Renders the application state to the given frame.
///
/// # Arguments
///
/// * `frame` - The `ratatui` frame to draw on.
/// * `app` - The current application state.
pub fn render(frame: &mut Frame, app: &App) {
    // Create a block with borders and a title
    let block = Block::default()
        .title(" Fiona ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    // Render the block to fill the entire terminal screen
    let area = frame.area();
    frame.render_widget(block, area);

    // Render the player character 'F' at the current coordinates.
    // We must ensure the coordinates are within the terminal bounds
    // to avoid panics when rendering out of bounds.
    let player_x = app.x.clamp(1, area.width.saturating_sub(2));
    let player_y = app.y.clamp(1, area.height.saturating_sub(2));

    let player = Paragraph::new("F").style(Style::default().fg(Color::Yellow));
    
    // Create a 1x1 rect for the player
    let player_area = Rect {
        x: player_x,
        y: player_y,
        width: 1,
        height: 1,
    };

    frame.render_widget(player, player_area);
}
