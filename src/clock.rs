use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use chrono::Local;

pub fn draw(frame: &mut Frame, area: Rect) {
    let time = Local::now();
    let time_str = time.format("%H:%M:%S").to_string();

    let clock_text = Paragraph::new(time_str)
        .block(Block::new().borders(Borders::ALL).title(" Clock "))
        .style(Style::default().fg(Color::Green))
        .alignment(Alignment::Center);

    frame.render_widget(clock_text, area);
}
