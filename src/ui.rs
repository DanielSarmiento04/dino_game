//! User interface rendering.
//!
//! This module handles drawing the game state to the terminal using `ratatui`.

use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Clear},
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
    let area = frame.area();

    // Create a block with borders and a title, including the score
    let title = format!(" Fiona | Score: {} ", app.score);
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    // Render the main block
    frame.render_widget(block, area);

    // Render the ground
    // We draw a line across the screen at ground_y + 1 (just below the player's feet)
    let ground_y = (app.ground_y as u16).saturating_add(1).clamp(1, area.height.saturating_sub(2));
    let ground_line = "-".repeat(area.width.saturating_sub(2) as usize);
    let ground_widget = Paragraph::new(ground_line).style(Style::default().fg(Color::Green));
    let ground_area = Rect {
        x: 1,
        y: ground_y,
        width: area.width.saturating_sub(2),
        height: 1,
    };
    frame.render_widget(ground_widget, ground_area);

    // Render the player character 'F'
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let player_x = (app.x as u16).clamp(1, area.width.saturating_sub(2));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let player_y = (app.y as u16).clamp(1, area.height.saturating_sub(2));

    let player = Paragraph::new("F").style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    let player_area = Rect {
        x: player_x,
        y: player_y,
        width: 1,
        height: 1,
    };
    frame.render_widget(player, player_area);

    // Render obstacles
    for obs in &app.obstacles {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let obs_x = (obs.x as u16).clamp(1, area.width.saturating_sub(2));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let obs_y = (obs.y as u16).clamp(1, area.height.saturating_sub(2));

        // Only render if it's within the inner bounds
        if obs_x > 0 && obs_x < area.width - 1 {
            let obstacle_widget = Paragraph::new("X").style(Style::default().fg(Color::Red));
            let obs_area = Rect {
                x: obs_x,
                y: obs_y,
                width: 1,
                height: 1,
            };
            frame.render_widget(obstacle_widget, obs_area);
        }
    }

    // Render Game Over overlay
    if app.game_over {
        let text = vec![
            Line::from(Span::styled(" GAME OVER ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
            Line::from(""),
            Line::from(format!("Final Score: {}", app.score)),
            Line::from(""),
            Line::from("Press 'R' to Restart"),
            Line::from("Press 'Q' to Quit"),
        ];

        let popup = Paragraph::new(text)
            .block(Block::default().borders(Borders::ALL).title(" You Died "))
            .alignment(Alignment::Center);

        // Calculate a centered rect for the popup
        let popup_area = centered_rect(40, 8, area);
        
        // Clear the area behind the popup so it doesn't overlap messily
        frame.render_widget(Clear, popup_area);
        frame.render_widget(popup, popup_area);
    }
}

/// Helper function to create a centered rectangle.
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
            ratatui::layout::Constraint::Percentage(percent_y),
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
            ratatui::layout::Constraint::Percentage(percent_x),
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
