# Plan: netman

## Goal

Bring netman onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same keys, the same
screens and overlays cell for cell, the same NetworkManager calls for each action, the
same config, flags, demo mode and exit codes. Done when §0 lists no pending item and
`scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md) as each lands):

- NetworkManager is a port, `libnetman::Network`, which `NmClient` implements: what an
  action does is tested against a fake, not only through the D-Bus double.
- Keys and time are the loop's ports (key events, the refresh tick and the auto-scan
  timer), so the loop is tested without a terminal or waiting.
- One screen, the connections: the list, the detail panel, the status and hints lines,
  and its overlays (help, password, hidden network, SIM PIN, add menus, VPN import, the
  editor, delete confirmation) as parts of its state.

## Interface

Unchanged: [README.md](../README.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libnetman | `connection/`, `nm/`, `vpn_plugins/` | As today |
| libnetman | `network/` | The `Network` port: state, connections, scan, activate, profiles, import, delete, SIM PIN, the state-change stream; `NmClient` implements it |
| netman-tui-ui | `tokens/` | The palette: active, dim, accent, warning, header, the selection |
| netman-tui-ui | `atoms/` | Key hints, a text field, a section header, a strength bar |
| netman-tui-ui | `molecules/` | A centred dialog, a menu, a form of fields, the help overlay |
| netman | `cli/`, `config/`, `settings/`, `logger/` | As today |
| netman | `ui/` | The loop over the network, key and timer ports |
| netman | `screens/connections/` | State and keys (the actions they ask for); `view_model/`; `view/` |
| netman | `widgets/` | A connection row, the detail panel, the editor, the prompts |
| netman | `app/` | Connecting (or demo mode), the terminal's setup and restore, the loop run |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn or done | 8 states (demo data, demo mode, empty, radios off, the VPN menu, three editors) × 40 key scripts × 5 terminal sizes: 1600 frames and the action each key returns (320 logs), captured before and compared after | Nothing ships until identical |
| An action calls NetworkManager differently | libnetman's D-Bus double (`nm/tests.rs`) keeps passing; the `Network` fake records each call the screen's actions make | Same |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (051644a).
- [x] 1.2 Workspace lints; public items documented; module folders with sibling tests;
      crate READMEs.
- [x] 1.3 `netman-tui-ui`: tokens, atoms, molecules, each tested on its own; the views
      draw with it. Done when the 1600 frames are identical.
- [x] 1.4 `libnetman::Network`; the app performs its actions through it.
- [x] 1.5 The loop with its ports in `ui/`, `screens/connections` as state + view model +
      view, `widgets/`, the fakes. Done when the frames and logs are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

### 2. Signals instead of polling

Close the remaining idle-cost item in [AUDIT.md](AUDIT.md) (§3, §7): drive refreshes from
NetworkManager (and, under `mobile`, ModemManager) D-Bus signals over `zbus` instead of
1 s polling, keeping `tick_rate` as a slow fallback (default 30 000 ms).

Asked (the user, 2026-12-18, QA selector): keep `--tick-rate` / `[ui] tick_rate` as a
fallback poll with the default raised from 1000 ms to 30000 ms; subscribe via `zbus` to
all relevant NetworkManager signals (state, radios, active connections, devices, saved
profiles, IP configs, scan completion, AP added/removed, AP signal strength) plus
ModemManager signals under `mobile`, debounced.

- [x] 2.1 `libnetman`: `NetworkEvent` (`ActiveStateChanged`, `Changed`) in `network/`,
      `nm/watch/` subscribing over `zbus` (`path_namespace` match rules + property-level
      signal filtering ignoring noisy fields such as `LastSeen`, `Bitrate`,
      `Device.Statistics`), `NmClient::watch_changes`, unit tests and `FakeNm` signal tests.
- [x] 2.2 `netman`: `Wake::NetworkChanged` in `ui/`, fixed-window debounced
      `NetworkEventWaiter` (150 ms) and delayed first fallback tick in `app/events/`,
      default `tick_rate` raised to 30 000 ms, docs (`README.md`, `examples/netman.toml`,
      `CHANGELOG.md`, `docs/AUDIT.md`), unit/integration tests, and before/after idle
      measurement against an isolated private bus + mock NM.

## Progress

- 1.1 051644a: lockfile only; every direct dependency was on its latest major.
- 1.2: `missing_docs` and `unsafe_code = "forbid"` for both crates. The config test
  that set `XDG_CONFIG_HOME` in the process (unsound beside parallel tests) now tests the
  path rule as a pure function. `profile` and `proxies` are module folders; the `ui/`
  files go in 1.5.
- 1.3: the 1600 frames and 320 action logs are identical. Published before `netman`,
  which needs it (`deploy.yml`); its own coverage flag (`test.yml`).
- 1.4: the app holds `Option<Box<dyn Network>>`; only connecting stays behind `dbus`, so
  its 17 other gates went. 8 tests drive the keys against `FakeNetwork`. The frames and
  logs are identical at all three feature levels (1920 files each).
- 1.5: the frames and logs are identical at all three feature levels. The binary, run in
  a pseudo-terminal with no system bus (so the demo, never the machine's NetworkManager):
  the list, help, the add menu and the scan message show, and `q` exits 0. 92 tests.
- 1.6: `scripts/gates.sh` passes with the `crates` gate ("3 crates follow
  docs/CRATES.md"); `stress.sh 20`: 20 x 5 binaries, no failures. Release builds are
  stripped (`[profile.release]`). The packaging dry run (`cargo publish --dry-run`) was
  not run.
- 2.1 (9bdd6bae): added `NetworkEvent` (`ActiveStateChanged`, `Changed`) in `libnetman::network`,
  `libnetman/src/nm/watch/` using `zbus` `path_namespace` match rules + property-level
  filtering, and `NmClient::watch_changes` (keeping `watch_active_state_changes`).
  All gates pass; `stress.sh 20`: 20 x 5 binaries, 0 failures.
- 2.2: wired `TerminalEvents` to `NmClient::watch_changes` with a 150 ms cancel-safe
  debounce window (`ActiveStateChanged` beats `Changed`), added `Wake::NetworkChanged`,
  delayed the first fallback tick, raised default `tick_rate` to 30 000 ms, and updated
  docs. Measured against an isolated private `dbus-daemon` mock NM (3 × 10 s idle):
  D-Bus calls 720 → 0, ctx switches 62.2/s → 0.0/s, CPU 0.2 % → 0.0 %, output
  0.02 → 0.00 KiB/s; live `PropertiesChanged` signal updated the pty screen immediately.
