pub mod details;
pub mod help;
pub mod layout;
pub mod log;
pub mod modal;
pub mod theme;
pub mod tree;

use ratatui::Frame;
// use ratatui_core::widgets::Widget;
// use tui_logger::{TuiLoggerLevelOutput, TuiLoggerWidget};

use crate::app::state::State;

pub fn render(frame: &mut Frame, state: &State) {
    let regions = layout::split(frame.area());

    tree::render(frame, regions.left, state);
    log::render(frame, regions.log, state);
    details::render(frame, regions.right, state);
    help::render(frame, regions.bottom, state);

    if state.modal.is_some() {
        modal::render(frame, regions.overlay, state);
    }
}
