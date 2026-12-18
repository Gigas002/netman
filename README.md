# netman

> TUI applet analogue of `network-manager-applet`.

`netman` provides a keyboard-driven interface for managing Wi-Fi, Ethernet, and
VPN connections through NetworkManager, using the same D-Bus API as the
GNOME panel applet.

![](examples/preview.png)

## Requirements

- A running **NetworkManager** daemon

## Features

### Connection list

- Saved profiles and in-range Wi-Fi access points, grouped by type (Wi-Fi,
  Ethernet, VPN)
- Real-time signal strength bars and connection status
- Visible-but-unsaved networks (connect-only; no edit or delete)
- `[ Connect to hidden… ]` entry for hidden Wi-Fi networks

### Connect and disconnect

- Connect / disconnect with a single keypress
- Password prompt for secured networks without saved credentials
- Transient status while activating or deactivating

### Networking controls

- Toggle all networking (`n`) and the Wi-Fi radio (`w`)
- Wi-Fi scan (`r` / `F5`) merges live AP data into the list

### Profiles

- **Edit** (`e`) saved Wi-Fi, Ethernet, and VPN profiles
- **Add** (`a`) new Wi-Fi, Ethernet, or VPN connections
- **Delete** (`D`) saved profiles with confirmation
- Connection editor mirrors nm-applet / `nm-connection-editor` basics:
  - **Autoconnect** and **auto-connect VPN** (Wi-Fi / Ethernet)
  - **IPv4 and IPv6** method, address, gateway, DNS
  - Ethernet: MTU, cloned MAC
- VPN: pick an installed plugin, import a file (`.ovpn`, etc.), or enter manual
  settings — gateway (plugin-specific key), credentials, OpenVPN port/protocol,
  VPNC group name

### Detail panel

- IPv4 and IPv6 address, gateway, and DNS (when connected)
- Wi-Fi: BSSID, band, security type
- VPN: plugin service type

## Usage

```
netman [OPTIONS]

Options:
  -c, --config <FILE>   Config file [default: ~/.config/netman/config.toml]
  -v, --verbose         Increase log level (-v = debug, -vv = trace)
      --log-file <FILE> Write logs to file (recommended with TUI)
      --tick-rate <MS>  Fallback refresh interval [default: 30000]
  -h, --help            Print help
  -V, --version         Print version
```

### Keybindings

| Key         | Action                                            |
| ----------- | ------------------------------------------------- |
| `↑` / `k`   | Move selection up                                 |
| `↓` / `j`   | Move selection down                               |
| `Enter`     | Connect to selected network                       |
| `d` / `Del` | Disconnect selected network                       |
| `D`         | Delete selected saved profile (with confirmation) |
| `e`         | Edit selected saved profile                       |
| `a`         | Add new connection                                |
| `r` / `F5`  | Scan for Wi-Fi networks                           |
| `n`         | Toggle networking on/off                          |
| `w`         | Toggle Wi-Fi radio on/off                         |
| `Tab` / `p` | Toggle detail panel                               |
| `?`         | Toggle help overlay                               |
| `Esc`       | Close overlay                                     |
| `q`         | Quit                                              |
| `Ctrl+C`    | Force quit                                        |

In modals (password prompt, connection editor, etc.): `Esc` cancels, `Enter`
confirms, `Tab` / `Shift+Tab` moves between fields. Password fields support
`Ctrl+H` to show/hide. Paste with your terminal's paste shortcut (often
`Ctrl+Shift+V`); a pasted line break is dropped rather than submitting the form.
