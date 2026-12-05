# netman

The terminal frontend: reads the command line and the config file, resolves the
settings, connects to NetworkManager (or shows demo data without it), and runs the
interface. What it does for a user is in the [top-level README](../README.md).

May depend on: `libnetman`, `netman-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `settings`, `logger` | The flags, the TOML file, the settings resolved from both, logging |
| `app` | The state, the keys and the actions they run, through `libnetman::Network` |
| `testing` | Fakes at the ports (tests only) |
| `ui` | Drawing the state, with `netman-tui-ui`'s pieces |
