use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

// Placeholder for now, I will build the full logic later
pub fn draw(frame: &mut Frame, area: Rect) {
    let widget = Paragraph::new("Calculator\n(Coming Soon)")
        .block(Block::new().borders(Borders::ALL).title(" Calculator "))
        .style(Style::default().fg(Color::White));

    frame.render_widget(widget, area);
}
