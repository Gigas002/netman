// SPDX-License-Identifier: GPL-3.0-only

//! Draws the connections screen's view model: the list and the detail panel side by side,
//! the status and hint lines below, then the help and the dialogs over everything.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Paragraph, Widget};

use super::view_model::{ConnectionsVm, Overlay};
use crate::widgets::{connection_list, detail_panel, keys};

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(frame: &mut Frame, vm: &ConnectionsVm) {
    let area = frame.area();
    let [body, status, hints] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let (list_area, detail_area) = if vm.detail.is_some() {
        let split = Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(body);
        (split[0], Some(split[1]))
    } else {
        (body, None)
    };
    let buf = frame.buffer_mut();
    connection_list::render(&vm.list, list_area, buf);
    if let (Some(detail), Some(detail_area)) = (&vm.detail, detail_area) {
        detail_panel::render(detail, detail_area, buf);
    }
    Paragraph::new(vm.status.clone()).render(status, buf);
    Paragraph::new(vm.hints.clone()).render(hints, buf);
    if vm.help {
        keys::HELP.render(area, buf);
    }
    for overlay in &vm.overlays {
        match overlay {
            Overlay::Dialog(dialog) => dialog.clone().render(area, buf),
            Overlay::Menu(menu) => menu.clone().render(area, buf),
        }
    }
}
