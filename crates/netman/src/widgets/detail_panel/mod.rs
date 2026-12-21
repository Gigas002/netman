// SPDX-License-Identifier: GPL-3.0-only

//! Detail panel — shows extended info for the currently selected connection.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};

use netman_core::connection::{ConnectionKind, ConnectionStatus};

use netman_tui_ui::{
    atoms::{field as atom, heading},
    tokens::theme,
};

use crate::screens::connections::ConnectionsScreen;

#[cfg(test)]
mod tests;

/// What the panel shows: the lines about `screen`'s selection.
#[derive(Debug, Clone, PartialEq)]
pub struct Props {
    /// The lines, wrapped when drawn.
    pub lines: Vec<Line<'static>>,
}

/// What the panel shows for `screen`'s selection.
pub fn props(screen: &ConnectionsScreen) -> Props {
    let lines = if screen.selected_hidden_wifi() {
        vec![
            heading::title("Connect to hidden network"),
            Line::raw(""),
            Line::styled(
                "  Enter the SSID and password of a network that does not broadcast its name.",
                Style::default().fg(theme::DIM),
            ),
            Line::raw(""),
            Line::styled(
                "  Press Enter to open the connection dialog.",
                Style::default().fg(theme::DIM),
            ),
        ]
    } else if let Some(conn) = screen.selected_conn() {
        build_lines(conn)
    } else {
        vec![Line::styled(
            "  No connection selected",
            Style::default().fg(theme::DIM),
        )]
    };

    Props { lines }
}

/// Draws `props` into `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    Paragraph::new(props.lines.clone())
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Details ")
                .border_style(Style::default().fg(theme::ACCENT)),
        )
        .render(area, buf);
}

fn build_lines(conn: &netman_core::connection::Connection) -> Vec<Line<'static>> {
    let mut lines: Vec<Line> = Vec::new();

    let status_color = match conn.status {
        ConnectionStatus::Active => theme::ACTIVE,
        ConnectionStatus::Activating | ConnectionStatus::Deactivating => theme::WARN,
        _ => theme::DIM,
    };

    // Header
    lines.push(Line::from(vec![
        Span::raw("  "),
        Span::styled(
            conn.status.indicator().to_string(),
            Style::default().fg(status_color),
        ),
        Span::raw(" "),
        Span::styled(
            conn.label().to_owned(),
            Style::default()
                .fg(status_color)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::raw(""));

    // Type-specific info
    match &conn.kind {
        ConnectionKind::Wifi(wifi) => {
            field(
                &mut lines,
                "Saved",
                if conn.saved {
                    "Yes"
                } else {
                    "No (visible only)"
                },
            );
            field(&mut lines, "Type", "Wi-Fi");
            field(&mut lines, "SSID", &wifi.ssid);
            field(&mut lines, "Security", wifi.security.label());
            field(
                &mut lines,
                "Signal",
                &format!("{}% {}", wifi.strength, wifi.strength_bar()),
            );
            if let Some(band) = wifi.band_label() {
                field(&mut lines, "Band", band);
            }
            if let Some(freq) = wifi.frequency {
                field(&mut lines, "Frequency", &format!("{freq} MHz"));
            }
            if let Some(bssid) = &wifi.bssid {
                field(&mut lines, "BSSID", bssid);
            }
        }
        ConnectionKind::Ethernet => {
            field(&mut lines, "Type", "Ethernet");
        }
        ConnectionKind::Vpn(vpn) => {
            field(&mut lines, "Type", "VPN");
            let short_type = vpn
                .service_type
                .split('.')
                .next_back()
                .unwrap_or(&vpn.service_type);
            field(&mut lines, "Plugin", short_type);
        }
        #[cfg(feature = "mobile")]
        ConnectionKind::Modem(modem) => {
            field(&mut lines, "Type", "Mobile");
            if let Some(apn) = &modem.apn {
                field(&mut lines, "APN", apn);
            }
            if let Some(name) = &modem.operator_name {
                field(&mut lines, "Operator", name);
            }
            if let Some(code) = &modem.operator_code {
                field(&mut lines, "MCC+MNC", code);
            }
            field(&mut lines, "Technology", modem.access_technology.label());
            field(
                &mut lines,
                "Signal",
                &format!("{}% {}", modem.signal_quality, modem.strength_bar()),
            );
            if modem.sim_locked {
                field(&mut lines, "SIM", "PIN required");
            }
        }
        ConnectionKind::Loopback => {
            field(&mut lines, "Type", "Loopback");
        }
        ConnectionKind::Other(t) => {
            field(&mut lines, "Type", t);
        }
    }

    if let Some(dev) = &conn.device {
        field(&mut lines, "Device", dev);
    }

    // IPv4 section
    if let Some(ip4) = &conn.ip4 {
        append_ip_section(
            &mut lines,
            "IPv4",
            ip4.address.as_str(),
            &ip4.gateway,
            &ip4.nameservers,
        );
    }

    // IPv6 section
    if let Some(ip6) = &conn.ip6 {
        append_ip_section(
            &mut lines,
            "IPv6",
            ip6.address.as_str(),
            &ip6.gateway,
            &ip6.nameservers,
        );
    }

    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(
        format!("  Status: {}", conn.status.label()),
        Style::default().fg(status_color),
    )));

    lines
}

fn append_ip_section(
    lines: &mut Vec<Line<'static>>,
    title: &str,
    address: &str,
    gateway: &Option<String>,
    nameservers: &[String],
) {
    lines.push(Line::raw(""));
    lines.push(heading::accent_section(title));
    field(lines, "Address", address);
    if let Some(gw) = gateway {
        field(lines, "Gateway", gw);
    }
    for (i, ns) in nameservers.iter().enumerate() {
        if i == 0 {
            field(lines, "DNS", ns);
        } else {
            field(lines, "", ns);
        }
    }
}

fn field(lines: &mut Vec<Line<'static>>, label: &str, value: &str) {
    lines.push(atom::labelled(
        &format!("{label:<11} "),
        Span::raw(value.to_owned()),
    ));
}
