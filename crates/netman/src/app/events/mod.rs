// SPDX-License-Identifier: GPL-3.0-only

//! The real [`Events`]: NetworkManager's change signals (coalesced in a short
//! debounce window), the fallback refresh tick, the auto-scan timer, and the
//! terminal's input, whichever comes first.

use std::pin::Pin;
use std::time::Duration;

use netman_core::NetworkEvent;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;

use crate::settings::Settings;
use crate::ui::events::{Events, Waiting, Wake};

#[cfg(test)]
mod tests;

/// Coalescing window for bursts of NetworkManager D-Bus signals.
const SIGNAL_DEBOUNCE: Duration = Duration::from_millis(150);

/// The terminal, signal stream and timers, as the loop's [`Events`].
pub struct TerminalEvents {
    tick: time::Interval,
    network_events: NetworkEventWaiter,
    scan_timer: Option<time::Interval>,
    input: UnboundedReceiver<std::io::Result<Event>>,
}

impl TerminalEvents {
    /// Starts the timers and the input thread: the fallback tick every `tick_rate`
    /// (starting one interval after launch), the auto-scan as `settings` say, and
    /// coalesced network signals from `network_events` when connected.
    pub fn new(
        settings: &Settings,
        network_events: Option<UnboundedReceiver<NetworkEvent>>,
    ) -> Self {
        Self {
            tick: fallback_tick_timer(settings),
            network_events: NetworkEventWaiter::new(network_events, SIGNAL_DEBOUNCE),
            scan_timer: auto_scan_timer(settings),
            input: spawn_input_reader(),
        }
    }
}

impl Events for TerminalEvents {
    fn next(&mut self) -> Waiting<'_> {
        Box::pin(async move {
            tokio::select! {
                _ = self.tick.tick() => Wake::Tick,
                event = self.network_events.wait() => match event {
                    Some(NetworkEvent::ActiveStateChanged) => Wake::StateChanged,
                    Some(NetworkEvent::Changed) => Wake::NetworkChanged,
                    None => Wake::Other,
                },
                _ = next_tick(&mut self.scan_timer) => Wake::AutoScan,
                event = self.input.recv() => match event {
                    Some(Ok(Event::Key(key))) if key.kind == KeyEventKind::Press => {
                        Wake::Key(key.code, key.modifiers)
                    }
                    Some(Ok(Event::Paste(text))) => Wake::Paste(text),
                    Some(Ok(_)) => Wake::Other,
                    Some(Err(e)) => Wake::Failed(format!("terminal event error: {e}")),
                    None => Wake::Failed("terminal input closed".into()),
                },
            }
        })
    }
}

/// Waits for NetworkManager change signals and coalesces bursts over a fixed
/// debounce window; never wakes without NM or once its watcher ended.
///
/// Pending state lives on `self`, so `wait()` is cancel-safe across
/// `tokio::select!`: a key press arriving mid-window does not lose the pending
/// event or reset its deadline.
struct NetworkEventWaiter {
    rx: Option<UnboundedReceiver<NetworkEvent>>,
    debounce: Duration,
    pending: Option<(NetworkEvent, Pin<Box<time::Sleep>>)>,
}

impl NetworkEventWaiter {
    fn new(rx: Option<UnboundedReceiver<NetworkEvent>>, debounce: Duration) -> Self {
        Self {
            rx,
            debounce,
            pending: None,
        }
    }

    /// The next coalesced event; `None` once when the channel closes while idle,
    /// then never again: a closed channel would answer at once, every time.
    async fn wait(&mut self) -> Option<NetworkEvent> {
        loop {
            if let Some((event, deadline)) = self.pending.as_mut() {
                match self.rx.as_mut() {
                    Some(rx) => {
                        tokio::select! {
                            biased;
                            () = deadline.as_mut() => {
                                let (ev, _) = self.pending.take().expect("pending checked above");
                                return Some(ev);
                            }
                            next = rx.recv() => match next {
                                Some(incoming) => *event = merge_event(*event, incoming),
                                None => {
                                    self.rx = None;
                                    let (ev, _) = self.pending.take().expect("pending checked above");
                                    return Some(ev);
                                }
                            }
                        }
                    }
                    None => {
                        deadline.as_mut().await;
                        let (ev, _) = self.pending.take().expect("pending checked above");
                        return Some(ev);
                    }
                }
            } else {
                let Some(rx) = self.rx.as_mut() else {
                    return std::future::pending().await;
                };
                match rx.recv().await {
                    Some(event) => {
                        let deadline = Box::pin(time::sleep(self.debounce));
                        self.pending = Some((event, deadline));
                    }
                    None => {
                        self.rx = None;
                        return None;
                    }
                }
            }
        }
    }
}

/// Merge two events in the same debounce window: `ActiveStateChanged` wins so
/// in-flight activation/deactivation messages still clear when a state transition
/// arrives alongside property updates.
fn merge_event(a: NetworkEvent, b: NetworkEvent) -> NetworkEvent {
    match (a, b) {
        (NetworkEvent::ActiveStateChanged, _) | (_, NetworkEvent::ActiveStateChanged) => {
            NetworkEvent::ActiveStateChanged
        }
        (NetworkEvent::Changed, NetworkEvent::Changed) => NetworkEvent::Changed,
    }
}

/// Fallback refresh timer: every `tick_rate` ms, starting one interval after
/// launch (connect() already performed the initial refresh).
fn fallback_tick_timer(settings: &Settings) -> time::Interval {
    let period = Duration::from_millis(settings.tick_rate);
    let mut tick = time::interval_at(time::Instant::now() + period, period);
    tick.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
    tick
}

/// The `[network] auto_scan` timer: every `scan_interval` seconds, starting
/// one interval after launch. `None` when automatic scans are off.
fn auto_scan_timer(settings: &Settings) -> Option<time::Interval> {
    if !settings.auto_scan || settings.scan_interval == 0 {
        return None;
    }
    let period = Duration::from_secs(settings.scan_interval);
    let mut timer = time::interval_at(time::Instant::now() + period, period);
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
    Some(timer)
}

/// Wait for the next tick of `timer`, or forever when there is none.
async fn next_tick(timer: &mut Option<time::Interval>) {
    match timer {
        Some(timer) => {
            timer.tick().await;
        }
        None => std::future::pending().await,
    }
}

/// Read terminal events on a thread of their own and hand them to the loop.
///
/// `event::read` blocks until there is input, so the event loop wakes only
/// when something happens, instead of polling every 50 ms. The thread ends
/// after a read error, or stays blocked in `read` until the process exits.
fn spawn_input_reader() -> tokio::sync::mpsc::UnboundedReceiver<std::io::Result<Event>> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    std::thread::spawn(move || {
        loop {
            let event = event::read();
            let failed = event.is_err();
            if tx.send(event).is_err() || failed {
                break;
            }
        }
    });
    rx
}
