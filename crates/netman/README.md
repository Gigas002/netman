# netman

The terminal frontend: reads the command line and the config file, resolves the
settings, connects to NetworkManager (or shows demo data without it), and runs the
interface. What it does for a user is in the [top-level README](../../README.md).

May depend on: `netman-core`, `netman-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `settings`, `logger` | The flags, the TOML file, the settings resolved from both, logging |
| `ui` | The loop over its ports: NetworkManager (`netman_core::Network`) and `events::Events` (debounced network signals, fallback ticks, the scan timer, keys) |
| `screens::connections` | The one screen: state and keys (`mod.rs`), dialogs, the editor, `actions` (through the network), `view_model`, `view` |
| `widgets` | The screen's pieces as `netman-tui-ui` dialogs, menus and lines: the list, the details, the status, each dialog, the keys |
| `app` | Start-up: connecting (or the demo), the terminal's setup and restore, the real events |
| `testing` | Fakes at the ports (tests only): `FakeNetwork`, `ScriptedEvents` |
