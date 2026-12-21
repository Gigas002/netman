# netman-core

netman's network library, without a terminal: the connections, devices and access points
NetworkManager knows, the profiles the editor changes, the installed VPN plugins, and the
D-Bus client that reads and changes them (feature `dbus`; mobile broadband behind
`mobile`). The binary (`netman`) draws them and turns keys into calls.

May depend on: no workspace crate; restricted libraries: `zbus`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `connection` | `Connection` and its kinds, `NmState`, `Connectivity`; `profile`: the editable profiles |
| `nm` | `NmClient`: NetworkManager (and ModemManager) over D-Bus |
| `network` | The `Network` port, which `NmClient` implements, so frontends are tested against a fake |
| `vpn_plugins` | The VPN plugins NetworkManager has installed |
| `error` | `Error`: what a call can fail with |
