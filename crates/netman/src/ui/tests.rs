use std::io;

use netman_core::connection::{ConnectionKind, ConnectionStatus, NmState};
use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::events::Wake;
use super::{Ports, run};
use crate::screens::connections::ConnectionsScreen;
use crate::testing::{FakeNetwork, ScriptedEvents, block_on};

fn key(c: char) -> Wake {
    Wake::Key(KeyCode::Char(c), KeyModifiers::NONE)
}

/// Runs the loop over `wakes` on `network`; returns its result and the frames drawn,
/// each as the screen's status message.
fn drive(
    screen: &mut ConnectionsScreen,
    network: Option<&FakeNetwork>,
    wakes: Vec<Wake>,
) -> (anyhow::Result<()>, Vec<Option<String>>) {
    let mut events = ScriptedEvents::new(wakes);
    let mut frames = Vec::new();
    let mut draw = |screen: &ConnectionsScreen| -> io::Result<()> {
        frames.push(screen.status_message.clone());
        Ok(())
    };
    let result = block_on(run(
        screen,
        Ports {
            network: network.map(|n| n as &dyn netman_core::Network),
            events: &mut events,
            draw: &mut draw,
        },
    ));
    (result, frames)
}

fn wired() -> netman_core::connection::Connection {
    netman_core::connection::Connection {
        id: "Wired".into(),
        uuid: "u-wired".into(),
        kind: ConnectionKind::Ethernet,
        status: ConnectionStatus::Inactive,
        ip4: None,
        ip6: None,
        device: Some("eth0".into()),
        saved: true,
    }
}

#[test]
fn q_quits_after_drawing_once_per_wake() {
    let mut screen = ConnectionsScreen::demo(true);
    let (result, frames) = drive(&mut screen, None, vec![Wake::Other, key('j'), key('q')]);
    assert!(result.is_ok());
    assert_eq!(frames.len(), 3);
}

#[test]
fn a_tick_refreshes_from_the_network() {
    let fake = FakeNetwork::default();
    {
        let mut state = fake.0.lock().unwrap();
        state.nm_state = NmState::Connecting;
        state.connections = vec![wired()];
    }
    let mut screen = ConnectionsScreen::live(true);
    let (_, _) = drive(&mut screen, Some(&fake), vec![Wake::Tick, key('q')]);
    assert_eq!(screen.nm_state, NmState::Connecting);
    assert!(
        screen
            .items
            .iter()
            .any(|i| i.as_connection().is_some_and(|c| c.id == "Wired"))
    );
}

#[test]
fn keys_run_their_action_through_the_network() {
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().connections = vec![wired()];
    let mut screen = ConnectionsScreen::live(true);
    let wakes = vec![
        Wake::Tick,
        Wake::Key(KeyCode::Down, KeyModifiers::NONE),
        Wake::Key(KeyCode::Enter, KeyModifiers::NONE),
        key('q'),
    ];
    let (result, _) = drive(&mut screen, Some(&fake), wakes);
    assert!(result.is_ok());
    assert_eq!(fake.calls(), ["activate u-wired"]);
}

#[test]
fn a_state_change_clears_an_in_flight_status() {
    let fake = FakeNetwork::default();
    let mut screen = ConnectionsScreen::live(true);
    screen.status_message = Some("Activating…".into());
    let (_, frames) = drive(&mut screen, Some(&fake), vec![Wake::StateChanged, key('q')]);
    assert_eq!(frames, [Some("Activating…".into()), None]);
}

#[test]
fn a_network_change_refreshes_without_clearing_an_in_flight_status() {
    let fake = FakeNetwork::default();
    {
        let mut state = fake.0.lock().unwrap();
        state.nm_state = NmState::Connecting;
        state.connections = vec![wired()];
    }
    let mut screen = ConnectionsScreen::live(true);
    screen.status_message = Some("Activating…".into());
    let (_, frames) = drive(
        &mut screen,
        Some(&fake),
        vec![Wake::NetworkChanged, key('q')],
    );
    assert_eq!(screen.nm_state, NmState::Connecting);
    assert!(
        screen
            .items
            .iter()
            .any(|i| i.as_connection().is_some_and(|c| c.id == "Wired"))
    );
    assert_eq!(
        frames,
        [Some("Activating…".into()), Some("Activating…".into())]
    );
}

#[test]
fn a_network_change_clears_scanning_when_last_scan_advances() {
    let fake = FakeNetwork::default();
    fake.0.lock().unwrap().last_scan = 100;
    let mut screen = ConnectionsScreen::live(true);
    let (_, _) = drive(&mut screen, Some(&fake), vec![key('r'), key('q')]);
    assert_eq!(screen.status_message.as_deref(), Some("Scanning…"));

    fake.0.lock().unwrap().last_scan = 200;
    let (_, _) = drive(
        &mut screen,
        Some(&fake),
        vec![Wake::NetworkChanged, key('q')],
    );
    assert_eq!(screen.status_message, None);
}

#[test]
fn pasted_text_reaches_the_open_field() {
    let mut screen = ConnectionsScreen::demo(true);
    screen.hidden_network_prompt = Some(crate::screens::connections::HiddenNetworkPrompt::new());
    let (_, _) = drive(
        &mut screen,
        None,
        vec![Wake::Paste("Cafe".into()), Wake::Failed("x".into())],
    );
    assert_eq!(screen.hidden_network_prompt.unwrap().ssid.text(), "Cafe");
}

#[test]
fn broken_input_ends_the_loop_with_its_error() {
    let mut screen = ConnectionsScreen::demo(true);
    let (result, frames) = drive(
        &mut screen,
        None,
        vec![Wake::Failed("terminal input closed".into())],
    );
    assert_eq!(result.unwrap_err().to_string(), "terminal input closed");
    assert_eq!(frames.len(), 1);
}

#[test]
fn a_failed_draw_ends_the_loop() {
    let mut screen = ConnectionsScreen::demo(true);
    let mut events = ScriptedEvents::new([key('j')]);
    let mut draw = |_: &ConnectionsScreen| -> io::Result<()> { Err(io::Error::other("gone")) };
    let result = block_on(run(
        &mut screen,
        Ports {
            network: None,
            events: &mut events,
            draw: &mut draw,
        },
    ));
    assert_eq!(result.unwrap_err().to_string(), "gone");
    assert_eq!(events.0.len(), 1, "nothing was read after the failed draw");
}
