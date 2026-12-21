// SPDX-License-Identifier: GPL-3.0-only

//! Connection list widget — the primary navigation surface.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, StatefulWidget},
};

use netman_core::connection::{ConnectionKind, ConnectionStatus};

use netman_tui_ui::{atoms::heading, tokens::theme};

use crate::screens::connections::{ConnectionsScreen, ListItem as AppListItem};

#[cfg(test)]
mod tests;

/// A row of the list.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// A group's heading, ruled to the list's edge when drawn.
    Group {
        /// The group's name, as shown.
        name: String,
        /// Drawn dim: the group is switched off.
        switched_off: bool,
    },
    /// A connection, or the hidden-network entry.
    Entry(Line<'static>),
}

/// What the list shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Props {
    /// In the top border.
    pub title: &'static str,
    /// The rows.
    pub rows: Vec<Row>,
    /// The highlighted row.
    pub selected: Option<usize>,
    /// The border in the accent, or dim when networking is off.
    pub networking: bool,
}

/// What `screen`'s list shows.
pub fn props(screen: &ConnectionsScreen) -> Props {
    let selectable: Vec<usize> = screen
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.is_selectable())
        .map(|(idx, _)| idx)
        .collect();
    let selected = selectable.get(screen.selected).copied();
    let rows = screen
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| match item {
            AppListItem::Header(title) => {
                let switched_off = title == "Wi-Fi" && !screen.wireless_enabled;
                Row::Group {
                    name: if switched_off {
                        format!("{title} (disabled)")
                    } else {
                        title.clone()
                    },
                    switched_off,
                }
            }
            AppListItem::Connection(conn) => Row::Entry(build_connection_row(conn, screen)),
            AppListItem::HiddenWifiConnect => {
                let style = if Some(idx) == selected {
                    Style::default()
                        .fg(theme::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::ACCENT)
                };
                Row::Entry(Line::from(Span::styled(" [ Connect to hidden… ]", style)))
            }
        })
        .collect();
    Props {
        title: list_title(screen),
        rows,
        selected,
        networking: screen.networking_enabled,
    }
}

/// Draws `props` into `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let rows: Vec<ListItem> = props
        .rows
        .iter()
        .map(|row| match row {
            Row::Group { name, switched_off } => {
                ListItem::new(heading::group_rule(name, area.width, *switched_off))
            }
            Row::Entry(line) => ListItem::new(line.clone()),
        })
        .collect();
    let mut state = ListState::default();
    state.select(props.selected);
    let list = List::new(rows)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(props.title)
                .border_style(Style::default().fg(if props.networking {
                    theme::ACCENT
                } else {
                    theme::DIM
                })),
        )
        .highlight_style(theme::selected_row());
    StatefulWidget::render(list, area, buf, &mut state);
}

fn list_title(screen: &ConnectionsScreen) -> &'static str {
    if screen.networking_enabled {
        " netman — NetworkManager "
    } else {
        " netman — NetworkManager (networking off) "
    }
}

fn connection_disabled(screen: &ConnectionsScreen, kind: &ConnectionKind) -> bool {
    if !screen.networking_enabled {
        return true;
    }
    matches!(kind, ConnectionKind::Wifi(_)) && !screen.wireless_enabled
}

fn build_connection_row(
    conn: &netman_core::connection::Connection,
    screen: &ConnectionsScreen,
) -> Line<'static> {
    let disabled = connection_disabled(screen, &conn.kind);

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

            Line::from(vec![
                indicator,
                name,
                visible,
                bar,
                strength_pct,
                lock,
                band,
            ])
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
            Line::from(vec![indicator, name, dev_label])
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
            Line::from(vec![indicator, name, vpn_label])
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

            Line::from(vec![
                indicator,
                name,
                bar,
                strength_pct,
                tech,
                operator,
                lock,
            ])
        }
        _ => {
            let name = Span::raw(format!(" {}", truncate(&conn.id, 30)));
            Line::from(name)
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
