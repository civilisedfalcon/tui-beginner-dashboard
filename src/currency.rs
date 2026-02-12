use crate::data::CurrencyData;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

//This function takes 'data' the same way as 'Weather' function does
pub fn draw(frame: &mut Frame, area: Rect, data: &CurrencyData) {
    let text = format!(
        "1 USD = {:.2} BRL\n(Updated: {})",
        data.usd_rate, data.last_updated
    );
    let widget = Paragraph::new(text)
        .block(Block::new().borders(Borders::ALL).title(" Currency "))
        .style(Style::default().fg(Color::White));

    frame.render_widget(widget, area);
}
