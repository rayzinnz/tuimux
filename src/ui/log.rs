use std::{fs::File, io::Write};

use anyhow::Result;
use chrono::Local;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders},
    Frame,
};
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerWidget};

use crate::app::state::State;

pub const LOG_TO_FILE:bool = false;

pub fn render(frame: &mut Frame, area: Rect, state: &State) {
    frame.render_widget(
        TuiLoggerWidget::default()
            .block(
                Block::default()
                    .title("Logs")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
            .output_timestamp(Some("%H:%M:%S".to_string()))
            .output_level(Some(TuiLoggerLevelOutput::Abbreviated))
            .style_error(Style::default().fg(Color::LightRed))
            .style_warn(Style::default().fg(Color::Yellow))
            .style_info(Style::default().fg(Color::Cyan))
            .style_debug(Style::default().fg(Color::Green))
            .style_trace(Style::default().fg(Color::Magenta))
            .state(&state.log_state),
        area,
    );
}

pub fn write_log_file(txt:&str) -> Result<()> {
    if !LOG_TO_FILE {
        return Ok(());
    }
    let now = Local::now();
    let mut file = File::options()
        .append(true)
        .create(true)
        .open("./log.log")?;
    writeln!(file, "{} {}", now.format("%H:%M:%S%.3f"), txt)?;
    Ok(())
}
