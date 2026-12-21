// SPDX-License-Identifier: GPL-3.0-only

//! The screen's dialogs and menus: what each holds while it is open.

use netman_core::connection::WifiSecurity;

use super::TextInput;

/// State for the Wi-Fi password modal.
pub struct PasswordPrompt {
    /// The network asking for a password.
    pub ssid: String,
    /// Its security mode.
    pub security: WifiSecurity,
    /// The password typed so far.
    pub input: TextInput,
    /// Whether the password is shown in clear.
    pub show_password: bool,
    /// The error shown under the field, if the last attempt failed.
    pub error: Option<String>,
}

impl PasswordPrompt {
    /// An empty prompt for `ssid`.
    pub fn new(ssid: String, security: WifiSecurity) -> Self {
        Self {
            ssid,
            security,
            input: TextInput::new(),
            show_password: false,
            error: None,
        }
    }
}

/// State for the SIM PIN unlock modal.
#[cfg(feature = "mobile")]
pub struct PinUnlockPrompt {
    /// The modem or SIM asking for its PIN.
    pub label: String,
    /// The PIN typed so far.
    pub input: TextInput,
    /// The error shown under the field, if the last attempt failed.
    pub error: Option<String>,
}

#[cfg(feature = "mobile")]
impl PinUnlockPrompt {
    /// An empty prompt for `label`.
    pub fn new(label: String) -> Self {
        Self {
            label,
            input: TextInput::new(),
            error: None,
        }
    }
}

/// Active field in the hidden-network modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenPromptField {
    /// The network name.
    Ssid,
    /// The security mode.
    Security,
    /// The password.
    Password,
}

/// Security choices for a hidden network, in the order ←/→ cycles them.
/// WEP and 802.1X can't be set up from the prompt (see
/// `wifi_connection_settings`).
pub const HIDDEN_SECURITY_CHOICES: [WifiSecurity; 4] = [
    WifiSecurity::Wpa2,
    WifiSecurity::Wpa3,
    WifiSecurity::None,
    WifiSecurity::Owe,
];

/// State for the hidden Wi-Fi connection modal.
pub struct HiddenNetworkPrompt {
    /// The network name typed so far.
    pub ssid: TextInput,
    /// The chosen security mode.
    pub security: WifiSecurity,
    /// The password typed so far.
    pub password: TextInput,
    /// The field keys go to.
    pub focused: HiddenPromptField,
    /// Whether the password is shown in clear.
    pub show_password: bool,
    /// The error shown under the field, if the last attempt failed.
    pub error: Option<String>,
}

impl Default for HiddenNetworkPrompt {
    fn default() -> Self {
        Self::new()
    }
}

impl HiddenNetworkPrompt {
    /// An empty prompt, WPA2 selected, the name focused.
    pub fn new() -> Self {
        Self {
            ssid: TextInput::new(),
            security: HIDDEN_SECURITY_CHOICES[0],
            password: TextInput::new(),
            focused: HiddenPromptField::Ssid,
            show_password: false,
            error: None,
        }
    }

    /// The text field with focus; none while the security choice has it.
    pub(super) fn focused_input_mut(&mut self) -> Option<&mut TextInput> {
        match self.focused {
            HiddenPromptField::Ssid => Some(&mut self.ssid),
            HiddenPromptField::Security => None,
            HiddenPromptField::Password => Some(&mut self.password),
        }
    }

    /// The fields Tab moves through: no password for open and OWE networks.
    pub(super) fn fields(&self) -> &'static [HiddenPromptField] {
        use HiddenPromptField::*;
        if self.security.needs_password() {
            &[Ssid, Security, Password]
        } else {
            &[Ssid, Security]
        }
    }

    pub(super) fn move_field(&mut self, forward: bool) {
        let fields = self.fields();
        let at = fields.iter().position(|f| *f == self.focused).unwrap_or(0);
        let next = if forward {
            (at + 1) % fields.len()
        } else {
            (at + fields.len() - 1) % fields.len()
        };
        self.focused = fields[next];
    }

    pub(super) fn cycle_security(&mut self, forward: bool) {
        let choices = HIDDEN_SECURITY_CHOICES;
        let at = choices
            .iter()
            .position(|s| *s == self.security)
            .unwrap_or(0);
        let next = if forward {
            (at + 1) % choices.len()
        } else {
            (at + choices.len() - 1) % choices.len()
        };
        self.security = choices[next];
    }
}

/// State for the delete-connection confirmation modal.
pub struct DeleteConfirmPrompt {
    /// The connection to delete.
    pub uuid: String,
    /// Its name, as shown.
    pub label: String,
    /// The error shown if the delete failed.
    pub error: Option<String>,
}

impl DeleteConfirmPrompt {
    /// A prompt for the connection `uuid`, named `label`.
    pub fn new(uuid: String, label: String) -> Self {
        Self {
            uuid,
            label,
            error: None,
        }
    }
}

/// Connection type offered in the add-connection menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewConnectionKind {
    /// A Wi-Fi connection.
    Wifi,
    /// A wired connection.
    Ethernet,
    /// A VPN.
    Vpn,
}

impl NewConnectionKind {
    /// Every kind, in menu order.
    pub fn all() -> &'static [Self] {
        &[Self::Wifi, Self::Ethernet, Self::Vpn]
    }

    /// The menu entry for this kind.
    pub fn label(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Ethernet => "Ethernet",
            Self::Vpn => "VPN",
        }
    }
}

/// State for the add-connection type picker.
pub struct AddConnectionMenu {
    /// The highlighted entry.
    pub selected: usize,
}

impl Default for AddConnectionMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl AddConnectionMenu {
    /// The menu with its first entry highlighted.
    pub fn new() -> Self {
        Self { selected: 0 }
    }

    pub(super) fn move_selection(&mut self, delta: i32) {
        let count = NewConnectionKind::all().len();
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
    }

    /// The kind highlighted.
    pub fn selected_kind(&self) -> NewConnectionKind {
        NewConnectionKind::all()[self.selected]
    }
}

/// VPN add sub-menu listing installed plugins plus import.
pub struct VpnAddMenu {
    /// The installed VPN plugins.
    pub plugins: Vec<netman_core::vpn_plugins::VpnPluginInfo>,
    /// The highlighted entry: a plugin, or the import entry after them.
    pub selected: usize,
}

impl VpnAddMenu {
    /// The number of entries: each plugin, then the import entry.
    pub fn item_count(&self) -> usize {
        self.plugins.len() + 1
    }

    /// The text of entry `idx`.
    pub fn item_label(&self, idx: usize) -> String {
        if let Some(plugin) = self.plugins.get(idx) {
            format!("Configure {}…", plugin.label)
        } else {
            "[ Import from file… ]".into()
        }
    }

    /// Whether entry `idx` is the import entry.
    pub fn is_import(&self, idx: usize) -> bool {
        idx >= self.plugins.len()
    }

    pub(super) fn move_selection(&mut self, delta: i32) {
        let count = self.item_count();
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
    }
}

/// State for the VPN file import modal.
pub struct VpnImportPrompt {
    /// The installed VPN plugins.
    pub plugins: Vec<netman_core::vpn_plugins::VpnPluginInfo>,
    /// The plugin that reads the file.
    pub selected_plugin: usize,
    /// The file's path typed so far.
    pub path: TextInput,
    /// Whether to bring the VPN up after importing it.
    pub activate_on_save: bool,
    /// The error shown if the import failed.
    pub error: Option<String>,
}

impl VpnImportPrompt {
    /// An empty prompt with the first plugin selected.
    pub fn new(plugins: Vec<netman_core::vpn_plugins::VpnPluginInfo>) -> Self {
        Self {
            plugins,
            selected_plugin: 0,
            path: TextInput::new(),
            activate_on_save: true,
            error: None,
        }
    }

    pub(super) fn cycle_plugin(&mut self, forward: bool) {
        if self.plugins.is_empty() {
            return;
        }
        let count = self.plugins.len();
        if forward {
            self.selected_plugin = (self.selected_plugin + 1) % count;
        } else {
            self.selected_plugin = (self.selected_plugin + count - 1) % count;
        }
    }
}
