use super::auto_scan_timer;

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
