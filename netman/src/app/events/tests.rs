use super::{StateChangeWaiter, auto_scan_timer};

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
        Some(std::time::Duration::from_secs(30))
    );
    settings.scan_interval = 0;
    assert!(auto_scan_timer(&settings).is_none());
    settings.scan_interval = 30;
    settings.auto_scan = false;
    assert!(auto_scan_timer(&settings).is_none());
}

/// Once the state-change channel closed (its watcher task ended), every wait returned at
/// once with nothing, and the loop redrew in a busy loop. The waiter now says so once and
/// then waits forever, as it does without NetworkManager.
#[test]
fn a_closed_state_change_channel_is_reported_once() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        drop(tx);
        let mut waiter = StateChangeWaiter::new(Some(rx));
        assert_eq!(waiter.wait().await, None);
        let again = tokio::select! {
            biased;
            changed = waiter.wait() => Some(changed),
            () = std::future::ready(()) => None,
        };
        assert_eq!(again, None, "a second wait must not be ready");
    });
}
