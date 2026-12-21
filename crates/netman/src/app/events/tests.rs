use std::time::Duration;

use netman_core::NetworkEvent;

use super::{NetworkEventWaiter, SIGNAL_DEBOUNCE, auto_scan_timer, fallback_tick_timer};

#[test]
fn auto_scan_timer_follows_settings() {
    let mut settings = crate::settings::Settings::default();
    assert!(settings.auto_scan);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let _guard = runtime.enter();
    assert_eq!(
        auto_scan_timer(&settings).map(|t| t.period()),
        Some(Duration::from_secs(30))
    );
    settings.scan_interval = 0;
    assert!(auto_scan_timer(&settings).is_none());
    settings.scan_interval = 30;
    settings.auto_scan = false;
    assert!(auto_scan_timer(&settings).is_none());
}

#[tokio::test(start_paused = true)]
async fn fallback_tick_waits_a_full_period_before_first_fire() {
    let settings = crate::settings::Settings::default();
    let mut tick = fallback_tick_timer(&settings);
    assert_eq!(tick.period(), Duration::from_millis(30_000));

    let immediate = tokio::select! {
        biased;
        _ = tick.tick() => true,
        () = std::future::ready(()) => false,
    };
    assert!(!immediate, "first fallback tick must not fire at t=0");

    let start = tokio::time::Instant::now();
    tick.tick().await;
    assert_eq!(start.elapsed(), Duration::from_millis(30_000));
}

/// Once the signal channel closed (its watcher task ended), every wait returned at
/// once with nothing, and the loop redrew in a busy loop. The waiter now says so once and
/// then waits forever, as it does without NetworkManager.
#[tokio::test(start_paused = true)]
async fn a_closed_signal_channel_is_reported_once() {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<NetworkEvent>();
    drop(tx);
    let mut waiter = NetworkEventWaiter::new(Some(rx), SIGNAL_DEBOUNCE);
    assert_eq!(waiter.wait().await, None);
    let again = tokio::select! {
        biased;
        changed = waiter.wait() => Some(changed),
        () = std::future::ready(()) => None,
    };
    assert_eq!(again, None, "a second wait must not be ready");
}

#[tokio::test(start_paused = true)]
async fn burst_of_changes_coalesces_into_one_wake() {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut waiter = NetworkEventWaiter::new(Some(rx), Duration::from_millis(150));

    for _ in 0..10 {
        tx.send(NetworkEvent::Changed).unwrap();
    }

    let start = tokio::time::Instant::now();
    assert_eq!(waiter.wait().await, Some(NetworkEvent::Changed));
    assert_eq!(start.elapsed(), Duration::from_millis(150));

    // Nothing else queued after the coalesced burst.
    let extra = tokio::select! {
        biased;
        ev = waiter.wait() => Some(ev),
        () = std::future::ready(()) => None,
    };
    assert_eq!(extra, None);
}

#[tokio::test(start_paused = true)]
async fn active_state_changed_wins_when_coalesced_with_changed() {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut waiter = NetworkEventWaiter::new(Some(rx), Duration::from_millis(150));

    // Changed first, ActiveStateChanged second.
    tx.send(NetworkEvent::Changed).unwrap();
    tx.send(NetworkEvent::ActiveStateChanged).unwrap();
    assert_eq!(waiter.wait().await, Some(NetworkEvent::ActiveStateChanged));

    // ActiveStateChanged first, Changed second.
    tx.send(NetworkEvent::ActiveStateChanged).unwrap();
    tx.send(NetworkEvent::Changed).unwrap();
    assert_eq!(waiter.wait().await, Some(NetworkEvent::ActiveStateChanged));
}

#[tokio::test(start_paused = true)]
async fn waiter_is_cancel_safe_across_select() {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut waiter = NetworkEventWaiter::new(Some(rx), Duration::from_millis(150));

    tx.send(NetworkEvent::Changed).unwrap();

    // Poll until the first signal arms the debounce window, then cancel mid-window
    // (as happens when a key press wins tokio::select!).
    let interrupted = tokio::select! {
        _ = waiter.wait() => false,
        () = tokio::time::sleep(Duration::from_millis(50)) => true,
    };
    assert!(interrupted);

    // Resuming finishes after the remaining 100 ms without losing the pending event.
    let resumed = tokio::time::Instant::now();
    assert_eq!(waiter.wait().await, Some(NetworkEvent::Changed));
    assert_eq!(resumed.elapsed(), Duration::from_millis(100));
}

#[tokio::test(start_paused = true)]
async fn closing_channel_flushes_pending_event_and_stops() {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut waiter = NetworkEventWaiter::new(Some(rx), Duration::from_millis(150));

    tx.send(NetworkEvent::Changed).unwrap();
    drop(tx);

    let start = tokio::time::Instant::now();
    assert_eq!(waiter.wait().await, Some(NetworkEvent::Changed));
    assert_eq!(start.elapsed(), Duration::ZERO);

    let again = tokio::select! {
        biased;
        ev = waiter.wait() => Some(ev),
        () = std::future::ready(()) => None,
    };
    assert_eq!(again, None, "must stay idle after flushing on close");
}
