// SPDX-License-Identifier: GPL-3.0-only

//! Connection list widget — the primary navigation surface.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};

use libnetman::connection::{ConnectionKind, ConnectionStatus};

use netman_tui_ui::{atoms::heading, tokens::theme};

use crate::app::{App, ListItem as AppListItem};

/// Render the scrollable connection list into `area`.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    // Build the visual rows.
    let connection_indices: Vec<usize> = app
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.is_selectable())
        .map(|(idx, _)| idx)
        .collect();

    let selected_item_idx = connection_indices.get(app.selected).copied();

    let rows: Vec<ListItem> = app
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| match item {
            AppListItem::Header(title) => {
                let disabled = title == "Wi-Fi" && !app.wireless_enabled;
                let name = if disabled {
                    format!("{title} (disabled)")
                } else {
                    title.clone()
                };
                ListItem::new(heading::group_rule(&name, area.width, disabled))
            }
            AppListItem::Connection(conn) => {
                let is_selected = Some(idx) == selected_item_idx;
                build_connection_row(conn, is_selected, app)
            }
            AppListItem::HiddenWifiConnect => {
                let style = if Some(idx) == selected_item_idx {
                    Style::default()
                        .fg(theme::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::ACCENT)
                };
                ListItem::new(Line::from(Span::styled(" [ Connect to hidden… ]", style)))
            }
        })
        .collect();

    // Convert our flat selected index (connection-only) to the list index.
    let mut list_state = ListState::default();
    list_state.select(selected_item_idx);

    let list = List::new(rows)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(list_title(app))
                .border_style(Style::default().fg(if app.networking_enabled {
                    theme::ACCENT
                } else {
                    theme::DIM
                })),
        )
        .highlight_style(theme::selected_row());

    frame.render_stateful_widget(list, area, &mut list_state);
}

fn list_title(app: &App) -> String {
    if app.networking_enabled {
        " netman — NetworkManager ".into()
    } else {
        " netman — NetworkManager (networking off) ".into()
    }
}

fn connection_disabled(app: &App, kind: &ConnectionKind) -> bool {
    if !app.networking_enabled {
        return true;
    }
    matches!(kind, ConnectionKind::Wifi(_)) && !app.wireless_enabled
}

fn build_connection_row<'a>(
    conn: &libnetman::connection::Connection,
    _selected: bool,
    app: &App,
) -> ListItem<'a> {
    let disabled = connection_disabled(app, &conn.kind);

    let status_color = if disabled {
        theme::DIM
    } else {
        match conn.status {
            ConnectionStatus::Active => theme::ACTIVE,
            ConnectionStatus::Activating | ConnectionStatus::Deactivating => theme::WARN,
            ConnectionStatus::Inactive => theme::PLAIN,
            ConnectionStatus::Unknown => theme::DIM,
        }
    };

    let indicator = Span::styled(
        format!(" {} ", conn.status.indicator()),
        Style::default().fg(status_color),
    );

    match &conn.kind {
        ConnectionKind::Wifi(wifi) => {
            let name_color = if disabled {
                theme::DIM
            } else if conn.is_active() {
                theme::ACTIVE
            } else {
                theme::PLAIN
            };
            let name = Span::styled(
                format!("{:<24}", truncate(&wifi.ssid, 22)),
                Style::default().fg(name_color),
            );

            let visible = if conn.saved {
                Span::raw("")
            } else {
                Span::styled(" +", Style::default().fg(theme::WARN))
            };

            let bar_color = if disabled {
                theme::DIM
            } else {
                theme::signal(wifi.strength)
            };
            let bar = Span::styled(wifi.strength_bar(), Style::default().fg(bar_color));

            let strength_pct = Span::styled(
                format!(" {:>3}%", wifi.strength),
                Style::default().fg(theme::DIM),
            );

            let lock = if wifi.security.is_secured() {
                Span::styled(" 🔒", Style::default())
            } else {
                Span::raw("   ")
            };

            let band = wifi
                .band_label()
                .map(|b| Span::styled(format!(" {b}"), Style::default().fg(theme::DIM)))
                .unwrap_or_else(|| Span::raw(""));

            ListItem::new(Line::from(vec![
                indicator,
                name,
                visible,
                bar,
                strength_pct,
                lock,
                band,
            ]))
        }
        ConnectionKind::Ethernet => {
            let device = conn.device.as_deref().unwrap_or("eth?");
            let name_color = if disabled {
                theme::DIM
            } else if conn.is_active() {
                theme::ACTIVE
            } else {
                theme::PLAIN
            };
            let name = Span::styled(
                format!("{:<24}", truncate(&conn.id, 22)),
                Style::default().fg(name_color),
            );
            let dev_label = Span::styled(format!(" [{device}]"), Style::default().fg(theme::DIM));
            ListItem::new(Line::from(vec![indicator, name, dev_label]))
        }
        ConnectionKind::Vpn(_) => {
            let name_color = if disabled {
                theme::DIM
            } else if conn.is_active() {
                theme::ACTIVE
            } else {
                theme::PLAIN
            };
            let name = Span::styled(
                format!("{:<24}", truncate(&conn.id, 22)),
                Style::default().fg(name_color),
            );
            let vpn_label = Span::styled(" VPN", Style::default().fg(theme::DIM));
            ListItem::new(Line::from(vec![indicator, name, vpn_label]))
        }
        #[cfg(feature = "mobile")]
        ConnectionKind::Modem(modem) => {
            let name_color = if disabled {
                theme::DIM
            } else if conn.is_active() {
                theme::ACTIVE
            } else if modem.sim_locked {
                theme::WARN
            } else {
                theme::PLAIN
            };
            let name = Span::styled(
                format!("{:<20}", truncate(&conn.id, 18)),
                Style::default().fg(name_color),
            );

            let bar_color = if disabled {
                theme::DIM
            } else {
                theme::signal(modem.signal_quality)
            };
            let bar = Span::styled(modem.strength_bar(), Style::default().fg(bar_color));

            let strength_pct = Span::styled(
                format!(" {:>3}%", modem.signal_quality),
                Style::default().fg(theme::DIM),
            );

            let tech = Span::styled(
                format!(" {}", modem.access_technology.label()),
                Style::default().fg(theme::DIM),
            );

            let operator = Span::styled(
                format!(" {}", truncate(modem.operator_label(), 12)),
                Style::default().fg(theme::DIM),
            );

            let lock = if modem.sim_locked {
                Span::styled(" 🔒", Style::default().fg(theme::WARN))
            } else {
                Span::raw("   ")
            };

            ListItem::new(Line::from(vec![
                indicator,
                name,
                bar,
                strength_pct,
                tech,
                operator,
                lock,
            ]))
        }
        _ => {
            let name = Span::raw(format!(" {}", truncate(&conn.id, 30)));
            ListItem::new(Line::from(name))
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_owned()
    } else {
        format!("{}…", chars[..max_chars - 1].iter().collect::<String>())
    }
}
