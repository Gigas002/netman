// SPDX-License-Identifier: GPL-3.0-only

//! The real [`Events`]: the refresh tick, NetworkManager's state changes, the auto-scan
//! timer and the terminal's input, whichever comes first.

use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;

use crate::settings::Settings;
use crate::ui::events::{Events, Waiting, Wake};

#[cfg(test)]
mod tests;

/// The terminal and the timers, as the loop's [`Events`].
pub struct TerminalEvents {
    tick: time::Interval,
    state_changes: StateChangeWaiter,
    scan_timer: Option<time::Interval>,
    input: UnboundedReceiver<std::io::Result<Event>>,
}

impl TerminalEvents {
    /// Starts the timers and the input thread: the tick every `tick_rate`, the auto-scan
    /// as `settings` say, state changes from `state_changes` when there is a receiver.
    pub fn new(settings: &Settings, state_changes: Option<UnboundedReceiver<()>>) -> Self {
        let mut tick = time::interval(Duration::from_millis(settings.tick_rate));
        tick.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
        Self {
            tick,
            state_changes: StateChangeWaiter::new(state_changes),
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
                changed = self.state_changes.wait() => match changed {
                    Some(()) => Wake::StateChanged,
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

/// Waits for NM active-connection state change signals; never, without NM or once its
/// watcher ended.
struct StateChangeWaiter {
    rx: Option<tokio::sync::mpsc::UnboundedReceiver<()>>,
}

impl StateChangeWaiter {
    fn new(rx: Option<tokio::sync::mpsc::UnboundedReceiver<()>>) -> Self {
        Self { rx }
    }

    /// The next state change; `None` once, when the channel closes (its watcher ended),
    /// then never again: a closed channel would answer at once, every time.
    async fn wait(&mut self) -> Option<()> {
        match self.rx.as_mut() {
            Some(rx) => {
                let changed = rx.recv().await;
                if changed.is_none() {
                    self.rx = None;
                }
                changed
            }
            None => std::future::pending().await,
        }
    }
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
