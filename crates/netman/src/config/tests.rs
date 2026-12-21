use super::*;

#[test]
fn load_returns_none_for_nonexistent_file() {
    let result = load(Some(Path::new("/nonexistent/path/netman.toml")));
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[test]
fn the_default_path_follows_xdg_then_home() {
    assert_eq!(
        default_path_from(Some("/xdg".into()), Some("/home/u".into())),
        Some(PathBuf::from("/xdg/netman/config.toml"))
    );
    assert_eq!(
        default_path_from(None, Some("/home/u".into())),
        Some(PathBuf::from("/home/u/.config/netman/config.toml"))
    );
    assert_eq!(default_path_from(None, None), None);
}

#[test]
fn load_parses_full_config() {
    use std::io::Write;
    let mut f = tempfile::NamedTempFile::new().unwrap();
    writeln!(
        f,
        r#"
[log]
level = "debug"
file = "/tmp/netman.log"

[ui]
tick_rate = 500
show_detail = true
list_height = 20

[network]
auto_scan = true
scan_interval = 30
"#
    )
    .unwrap();

    let cfg = load(Some(f.path())).unwrap().unwrap();
    assert_eq!(cfg.log.level.as_deref(), Some("debug"));
    assert_eq!(cfg.ui.tick_rate, Some(500));
    assert!(cfg.ui.show_detail.unwrap());
    assert!(cfg.network.auto_scan.unwrap());
    assert_eq!(cfg.network.scan_interval, Some(30));
}

#[test]
fn load_parses_empty_toml() {
    use std::io::Write;
    let mut f = tempfile::NamedTempFile::new().unwrap();
    writeln!(f).unwrap();
    let cfg = load(Some(f.path())).unwrap().unwrap();
    assert!(cfg.log.level.is_none());
    assert!(cfg.ui.tick_rate.is_none());
}

#[test]
fn load_rejects_unknown_fields() {
    use std::io::Write;
    let mut f = tempfile::NamedTempFile::new().unwrap();
    writeln!(f, "unknown_top_level_key = true").unwrap();
    let result = load(Some(f.path()));
    assert!(result.is_err());
}

#[test]
fn load_rejects_zero_tick_rate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "[ui]\ntick_rate = 0\n").unwrap();

    let err = load(Some(&path)).unwrap_err();

    assert!(format!("{err:#}").contains("tick_rate must be at least 1"));
}
