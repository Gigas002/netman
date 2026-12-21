// SPDX-License-Identifier: GPL-3.0-only

//! The connections screen: its state (the list, the selection, the radios, the open
//! dialog), the keys and the [`Action`] each asks for. [`actions`] carries actions out
//! through the `Network` port; [`view_model`] and [`view`] draw it.

pub mod actions;
mod demo;
pub mod dialogs;
pub mod editor;
pub mod text_input;
pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

use netman_core::connection::{
    Connection, ConnectionKind, ConnectionProfile, NmState, VpnProfile, WifiSecurity,
};
use ratatui::crossterm::event::{KeyCode, KeyModifiers};

pub use dialogs::*;
pub use editor::{ConnectionEditor, EditorFieldId, EditorMode};
pub use text_input::TextInput;

use demo::{demo_connections, demo_vpn_plugins};
use editor::{blank_profile_for, demo_profile_from_connection};

/// The connections screen's state.
pub struct ConnectionsScreen {
    /// Flat list of connection items (section headers interleaved).
    pub items: Vec<ListItem>,
    /// Index of the currently focused connection (not section headers).
    pub selected: usize,
    /// Whether the detail panel is visible.
    pub show_detail: bool,
    /// Overall NM daemon state.
    pub nm_state: NmState,
    /// Whether NM networking (all devices) is enabled.
    pub networking_enabled: bool,
    /// Whether the Wi-Fi radio is enabled.
    pub wireless_enabled: bool,
    /// Whether the app is operating without a live NM daemon.
    pub demo_mode: bool,
    /// Help overlay visible.
    pub show_help: bool,
    /// Status message shown in the status bar (clears after NM state changes).
    pub status_message: Option<String>,
    /// Wi-Fi password overlay for connecting to unsaved networks.
    pub password_prompt: Option<PasswordPrompt>,
    /// Hidden-network overlay (SSID + password).
    pub hidden_network_prompt: Option<HiddenNetworkPrompt>,
    /// Connection profile editor overlay.
    pub connection_editor: Option<ConnectionEditor>,
    /// Add-connection type picker.
    pub add_connection_menu: Option<AddConnectionMenu>,
    /// VPN-specific add sub-menu.
    pub vpn_add_menu: Option<VpnAddMenu>,
    /// VPN file import overlay.
    pub vpn_import_prompt: Option<VpnImportPrompt>,
    /// Delete saved profile confirmation overlay.
    pub delete_confirm_prompt: Option<DeleteConfirmPrompt>,
    /// NM's `LastScan` when the user asked for a scan; the scan is done when
    /// it changes.
    scan_pending: Option<i64>,
    /// SIM PIN unlock overlay for locked mobile broadband modems.
    #[cfg(feature = "mobile")]
    pub pin_unlock_prompt: Option<PinUnlockPrompt>,
}

/// A single row in the connection list.
pub enum ListItem {
    /// A section title (Wi-Fi, Ethernet, VPN, …).
    Header(String),
    /// A connection.
    Connection(Box<Connection>),
    /// The entry that opens the hidden-network prompt.
    HiddenWifiConnect,
}

impl ListItem {
    /// The connection, if this row is one.
    pub fn as_connection(&self) -> Option<&Connection> {
        match self {
            Self::Connection(c) => Some(c),
            Self::Header(_) | Self::HiddenWifiConnect => None,
        }
    }

    /// Whether this row is a connection.
    pub fn is_connection(&self) -> bool {
        matches!(self, Self::Connection(_))
    }

    /// Whether the cursor can rest on this row.
    pub fn is_selectable(&self) -> bool {
        matches!(self, Self::Connection(_) | Self::HiddenWifiConnect)
    }

    /// Identity of a selectable row across refreshes.
    fn key(&self) -> Option<&str> {
        match self {
            Self::Connection(c) => Some(&c.uuid),
            Self::HiddenWifiConnect => Some(""),
            Self::Header(_) => None,
        }
    }
}

/// What a key asks for.
pub enum Action {
    /// Leave netman.
    Quit,
    /// Nothing to do beyond what the key already changed.
    Continue,
    /// Bring up the saved connection with this UUID.
    Activate(String),
    /// Take down the active connection with this UUID.
    Deactivate(String),
    /// Scan for Wi-Fi networks.
    Scan,
    /// Turn networking on or off.
    ToggleNetworking,
    /// Turn the Wi-Fi radio on or off.
    ToggleWireless,
    /// Connect to a Wi-Fi network without a saved profile.
    ConnectUnsaved {
        /// The network's name.
        ssid: String,
        /// Its security mode.
        security: WifiSecurity,
        /// The password, if it needs one.
        password: Option<String>,
        /// Whether it hides its name.
        hidden: bool,
    },
    /// Open the editor on the saved connection with this UUID.
    EditConnection(String),
    /// Save the open editor's profile.
    SaveConnection,
    /// Import a VPN configuration file.
    ImportVpn {
        /// The VPN plugin that reads it.
        plugin_name: String,
        /// The file.
        path: String,
        /// Whether to bring the VPN up after.
        activate: bool,
    },
    /// Delete the saved connection with this UUID.
    DeleteConnection(String),
    /// Unlock the SIM.
    #[cfg(feature = "mobile")]
    UnlockSim {
        /// Its PIN.
        pin: String,
    },
}

impl ConnectionsScreen {
    /// A screen for a live NetworkManager, empty until its first refresh.
    pub fn live(show_detail: bool) -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            show_detail,
            nm_state: NmState::Unknown,
            networking_enabled: true,
            wireless_enabled: true,
            demo_mode: false,
            show_help: false,
            status_message: None,
            password_prompt: None,
            hidden_network_prompt: None,
            connection_editor: None,
            add_connection_menu: None,
            vpn_add_menu: None,
            vpn_import_prompt: None,
            delete_confirm_prompt: None,
            scan_pending: None,
            #[cfg(feature = "mobile")]
            pin_unlock_prompt: None,
        }
    }

    /// The demo: sample connections, for when NetworkManager isn't there.
    pub fn demo(show_detail: bool) -> Self {
        let mut screen = Self {
            nm_state: NmState::ConnectedGlobal,
            demo_mode: true,
            status_message: Some("Demo mode — NetworkManager not available".into()),
            ..Self::live(show_detail)
        };
        screen.set_items(demo_connections());
        screen
    }

    fn move_selection(&mut self, delta: i32) {
        let indices = self.connection_indices();
        if indices.is_empty() {
            return;
        }
        let conn_count = indices.len();
        let new = (self.selected as i32 + delta).rem_euclid(conn_count as i32) as usize;
        self.selected = new;
    }

    /// Replace the list, keeping the selection on the same entry.
    ///
    /// Every refresh re-sorts Wi-Fi by signal strength, so the entry at the
    /// selected position changes; Enter or `d` must act on the one the user
    /// picked. When that entry is gone, the position is kept (clamped).
    fn set_items(&mut self, items: Vec<ListItem>) {
        let key = self
            .selected_list_item()
            .and_then(ListItem::key)
            .map(str::to_owned);
        self.items = items;
        let selectable: Vec<&ListItem> = self.items.iter().filter(|i| i.is_selectable()).collect();
        let found = key.and_then(|key| {
            selectable
                .iter()
                .position(|i| i.key() == Some(key.as_str()))
        });
        self.selected = match found {
            Some(idx) => idx,
            None => self.selected.min(selectable.len().saturating_sub(1)),
        };
    }

    /// Hands a key to the open dialog or the list; returns what it asks for.
    pub fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Action {
        if let Some(action) = self.handle_delete_confirm_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_connection_editor_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_vpn_import_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_vpn_add_menu_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_add_connection_menu_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_hidden_network_key(code, modifiers) {
            return action;
        }
        if let Some(action) = self.handle_password_key(code, modifiers) {
            return action;
        }
        #[cfg(feature = "mobile")]
        if let Some(action) = self.handle_pin_unlock_key(code, modifiers) {
            return action;
        }

        match code {
            KeyCode::Char('q') | KeyCode::Char('Q') => return Action::Quit,
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                return Action::Quit;
            }
            KeyCode::Char('?') => self.show_help = !self.show_help,
            KeyCode::Esc if self.show_help => self.show_help = false,
            KeyCode::Tab | KeyCode::Char('p') => self.show_detail = !self.show_detail,
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Enter => return self.connect_selected(),
            KeyCode::Char('d') => return self.disconnect_selected(),
            KeyCode::Delete => return self.disconnect_selected(),
            KeyCode::Char('D') => return self.delete_selected(),
            KeyCode::Char('r') | KeyCode::F(5) => {
                if !self.wireless_enabled {
                    self.status_message = Some("Wi-Fi is disabled.".into());
                    return Action::Continue;
                }
                self.status_message = Some(SCANNING.into());
                return Action::Scan;
            }
            KeyCode::Char('n') => return Action::ToggleNetworking,
            KeyCode::Char('w') => return Action::ToggleWireless,
            KeyCode::Char('e') => return self.edit_selected(),
            KeyCode::Char('a') => return self.open_add_connection_menu(),
            _ => {}
        }
        Action::Continue
    }

    fn handle_delete_confirm_key(
        &mut self,
        code: KeyCode,
        _modifiers: KeyModifiers,
    ) -> Option<Action> {
        let prompt = self.delete_confirm_prompt.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.delete_confirm_prompt = None;
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                let uuid = prompt.uuid.clone();
                Some(Action::DeleteConnection(uuid))
            }
            _ => Some(Action::Continue),
        }
    }

    fn handle_connection_editor_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
    ) -> Option<Action> {
        let editor = self.connection_editor.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.connection_editor = None;
                Some(Action::Continue)
            }
            KeyCode::Tab | KeyCode::BackTab => {
                if code == KeyCode::Tab {
                    editor.next_field();
                } else {
                    editor.prev_field();
                }
                Some(Action::Continue)
            }
            KeyCode::Enter => Some(Action::SaveConnection),
            KeyCode::Left => {
                editor.cycle_choice(false);
                Some(Action::Continue)
            }
            KeyCode::Right => {
                editor.cycle_choice(true);
                Some(Action::Continue)
            }
            KeyCode::Char(' ') => {
                if matches!(
                    editor.focused_field(),
                    Some(EditorFieldId::Hidden)
                        | Some(EditorFieldId::Activate)
                        | Some(EditorFieldId::Autoconnect)
                ) {
                    editor.cycle_choice(true);
                } else if let Some(input) = editor.focused_input_mut() {
                    input.insert_str(" ");
                    editor.error = None;
                }
                Some(Action::Continue)
            }
            KeyCode::Char('h') | KeyCode::Char('H')
                if modifiers.contains(KeyModifiers::CONTROL) =>
            {
                editor.show_secrets = !editor.show_secrets;
                Some(Action::Continue)
            }
            _ => {
                if let Some(field) = editor.focused_field() {
                    if field.is_read_only() || field.is_choice() || field.is_toggle() {
                        return Some(Action::Continue);
                    }
                    if let Some(input) = editor.focused_input_mut()
                        && input.handle_key(code, modifiers)
                    {
                        editor.error = None;
                    }
                }
                Some(Action::Continue)
            }
        }
    }

    fn handle_add_connection_menu_key(
        &mut self,
        code: KeyCode,
        _modifiers: KeyModifiers,
    ) -> Option<Action> {
        let menu = self.add_connection_menu.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.add_connection_menu = None;
                Some(Action::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                menu.move_selection(-1);
                Some(Action::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                menu.move_selection(1);
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                let kind = menu.selected_kind();
                self.add_connection_menu = None;
                if kind == NewConnectionKind::Vpn {
                    self.open_vpn_add_menu();
                } else {
                    self.open_new_connection_editor(kind);
                }
                Some(Action::Continue)
            }
            _ => Some(Action::Continue),
        }
    }

    fn handle_vpn_add_menu_key(
        &mut self,
        code: KeyCode,
        _modifiers: KeyModifiers,
    ) -> Option<Action> {
        let menu = self.vpn_add_menu.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.vpn_add_menu = None;
                Some(Action::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                menu.move_selection(-1);
                Some(Action::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                menu.move_selection(1);
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                let selected = menu.selected;
                let plugins = menu.plugins.clone();
                if menu.is_import(selected) {
                    self.vpn_add_menu = None;
                    self.vpn_import_prompt = Some(VpnImportPrompt::new(plugins));
                    Some(Action::Continue)
                } else if let Some(plugin) = plugins.get(selected).cloned() {
                    self.vpn_add_menu = None;
                    self.open_vpn_manual_editor(&plugin);
                    Some(Action::Continue)
                } else {
                    Some(Action::Continue)
                }
            }
            _ => Some(Action::Continue),
        }
    }

    fn handle_vpn_import_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
        let prompt = self.vpn_import_prompt.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.vpn_import_prompt = None;
                Some(Action::Continue)
            }
            KeyCode::Left => {
                prompt.cycle_plugin(false);
                Some(Action::Continue)
            }
            KeyCode::Right => {
                prompt.cycle_plugin(true);
                Some(Action::Continue)
            }
            KeyCode::Char(' ') => {
                prompt.activate_on_save = !prompt.activate_on_save;
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                let path = prompt.path.text().trim().to_owned();
                if path.is_empty() {
                    prompt.error = Some("File path is required.".into());
                    return Some(Action::Continue);
                }
                let Some(plugin) = prompt.plugins.get(prompt.selected_plugin) else {
                    prompt.error = Some("No VPN plugin selected.".into());
                    return Some(Action::Continue);
                };
                Some(Action::ImportVpn {
                    plugin_name: plugin.name.clone(),
                    path,
                    activate: prompt.activate_on_save,
                })
            }
            _ => {
                if prompt.path.handle_key(code, modifiers) {
                    prompt.error = None;
                }
                Some(Action::Continue)
            }
        }
    }

    fn handle_hidden_network_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
    ) -> Option<Action> {
        let prompt = self.hidden_network_prompt.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.hidden_network_prompt = None;
                Some(Action::Continue)
            }
            KeyCode::Tab | KeyCode::BackTab => {
                prompt.move_field(code == KeyCode::Tab);
                Some(Action::Continue)
            }
            KeyCode::Left | KeyCode::Right if prompt.focused == HiddenPromptField::Security => {
                prompt.cycle_security(code == KeyCode::Right);
                prompt.error = None;
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                let ssid = prompt.ssid.text().trim().to_owned();
                if ssid.is_empty() {
                    prompt.error = Some("SSID is required.".into());
                    prompt.focused = HiddenPromptField::Ssid;
                    return Some(Action::Continue);
                }
                let security = prompt.security;
                let password = if security.needs_password() {
                    let password = prompt.password.text().to_owned();
                    if password.is_empty() {
                        prompt.error = Some(format!(
                            "{} needs a password; ←/→ on Security for Open or OWE.",
                            security.label()
                        ));
                        prompt.focused = HiddenPromptField::Password;
                        return Some(Action::Continue);
                    }
                    Some(password)
                } else {
                    None
                };
                Some(Action::ConnectUnsaved {
                    ssid,
                    security,
                    password,
                    hidden: true,
                })
            }
            KeyCode::Char('h') | KeyCode::Char('H')
                if modifiers.contains(KeyModifiers::CONTROL) =>
            {
                prompt.show_password = !prompt.show_password;
                Some(Action::Continue)
            }
            _ => {
                if let Some(input) = prompt.focused_input_mut()
                    && input.handle_key(code, modifiers)
                {
                    prompt.error = None;
                }
                Some(Action::Continue)
            }
        }
    }

    fn handle_password_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
        let prompt = self.password_prompt.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.password_prompt = None;
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                if prompt.security.needs_password() && prompt.input.is_empty() {
                    prompt.error = Some("Password is required.".into());
                    return Some(Action::Continue);
                }
                let ssid = prompt.ssid.clone();
                let security = prompt.security;
                let password = if prompt.security.needs_password() {
                    Some(prompt.input.text().to_owned())
                } else {
                    None
                };
                Some(Action::ConnectUnsaved {
                    ssid,
                    security,
                    password,
                    hidden: false,
                })
            }
            KeyCode::Char('h') | KeyCode::Char('H')
                if modifiers.contains(KeyModifiers::CONTROL) =>
            {
                prompt.show_password = !prompt.show_password;
                Some(Action::Continue)
            }
            _ => {
                if prompt.input.handle_key(code, modifiers) {
                    prompt.error = None;
                }
                Some(Action::Continue)
            }
        }
    }

    #[cfg(feature = "mobile")]
    fn handle_pin_unlock_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
        let prompt = self.pin_unlock_prompt.as_mut()?;

        match code {
            KeyCode::Esc => {
                self.pin_unlock_prompt = None;
                Some(Action::Continue)
            }
            KeyCode::Enter => {
                if prompt.input.is_empty() {
                    prompt.error = Some("PIN is required.".into());
                    return Some(Action::Continue);
                }
                let pin = prompt.input.text().to_owned();
                Some(Action::UnlockSim { pin })
            }
            _ => {
                if prompt.input.handle_key(code, modifiers) {
                    prompt.error = None;
                }
                Some(Action::Continue)
            }
        }
    }

    /// Inserts pasted text into the focused text field, if any.
    pub fn handle_paste(&mut self, text: &str) {
        // Every input is one line: a copied password or path often ends in
        // a newline, which would otherwise become part of it.
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        let text = text.as_str();
        if let Some(prompt) = &mut self.vpn_import_prompt {
            prompt.path.insert_str(text);
            prompt.error = None;
            return;
        }
        if let Some(editor) = &mut self.connection_editor {
            if let Some(input) = editor.focused_input_mut() {
                input.insert_str(text);
                editor.error = None;
            }
            return;
        }
        if let Some(prompt) = &mut self.hidden_network_prompt {
            if let Some(input) = prompt.focused_input_mut() {
                input.insert_str(text);
                prompt.error = None;
            }
            return;
        }
        if let Some(prompt) = &mut self.password_prompt {
            prompt.input.insert_str(text);
            prompt.error = None;
        }
        #[cfg(feature = "mobile")]
        if let Some(prompt) = &mut self.pin_unlock_prompt {
            prompt.input.insert_str(text);
            prompt.error = None;
        }
    }

    fn connection_indices(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, i)| i.is_selectable())
            .map(|(idx, _)| idx)
            .collect()
    }

    fn selected_list_item(&self) -> Option<&ListItem> {
        let indices = self.connection_indices();
        let item_idx = *indices.get(self.selected)?;
        self.items.get(item_idx)
    }

    fn selected_connection(&self) -> Option<&Connection> {
        self.selected_list_item()?.as_connection()
    }

    fn connect_selected(&mut self) -> Action {
        if matches!(self.selected_list_item(), Some(ListItem::HiddenWifiConnect)) {
            if !self.demo_mode {
                if !self.networking_enabled {
                    self.status_message = Some("Networking is disabled.".into());
                    return Action::Continue;
                }
                if !self.wireless_enabled {
                    self.status_message = Some("Wi-Fi is disabled.".into());
                    return Action::Continue;
                }
            }
            self.hidden_network_prompt = Some(HiddenNetworkPrompt::new());
            return Action::Continue;
        }

        if self.demo_mode {
            self.status_message = Some("Demo mode — connect not available".into());
            return Action::Continue;
        }

        if !self.networking_enabled {
            self.status_message = Some("Networking is disabled.".into());
            return Action::Continue;
        }

        let Some(conn) = self.selected_connection().cloned() else {
            return Action::Continue;
        };

        if matches!(conn.kind, netman_core::connection::ConnectionKind::Wifi(_))
            && !self.wireless_enabled
        {
            self.status_message = Some("Wi-Fi is disabled.".into());
            return Action::Continue;
        }

        if !conn.is_saved() {
            let netman_core::connection::ConnectionKind::Wifi(wifi) = &conn.kind else {
                return Action::Continue;
            };
            if matches!(wifi.security, WifiSecurity::Enterprise | WifiSecurity::Wep) {
                self.status_message = Some(format!(
                    "{} networks cannot be connected from here.",
                    wifi.security.label()
                ));
                return Action::Continue;
            }
            if wifi.security.needs_password() {
                self.password_prompt = Some(PasswordPrompt::new(wifi.ssid.clone(), wifi.security));
                return Action::Continue;
            }
            return Action::ConnectUnsaved {
                ssid: wifi.ssid.clone(),
                security: wifi.security,
                password: None,
                hidden: false,
            };
        }

        if conn.is_active() {
            self.status_message = Some(format!("'{}' is already connected.", conn.label()));
            return Action::Continue;
        }

        #[cfg(feature = "mobile")]
        if let ConnectionKind::Modem(modem) = &conn.kind
            && modem.sim_locked
        {
            self.pin_unlock_prompt = Some(PinUnlockPrompt::new(conn.label().to_owned()));
            return Action::Continue;
        }

        self.status_message = Some("Activating…".into());
        Action::Activate(conn.uuid)
    }

    fn disconnect_selected(&mut self) -> Action {
        if self.demo_mode {
            self.status_message = Some("Demo mode — disconnect not available".into());
            return Action::Continue;
        }

        let Some(conn) = self.selected_connection().cloned() else {
            return Action::Continue;
        };

        if !conn.is_saved() {
            self.status_message = Some(format!("'{}' is a visible network only.", conn.label()));
            return Action::Continue;
        }

        if !conn.is_active() {
            self.status_message = Some(format!("'{}' is not active.", conn.label()));
            return Action::Continue;
        }

        self.status_message = Some("Deactivating…".into());
        Action::Deactivate(conn.uuid)
    }

    fn delete_selected(&mut self) -> Action {
        if matches!(self.selected_list_item(), Some(ListItem::HiddenWifiConnect)) {
            return Action::Continue;
        }

        let Some(conn) = self.selected_connection().cloned() else {
            return Action::Continue;
        };

        if !conn.is_saved() {
            self.status_message = Some("Only saved profiles can be deleted.".into());
            return Action::Continue;
        }

        self.delete_confirm_prompt = Some(DeleteConfirmPrompt::new(
            conn.uuid.clone(),
            conn.label().to_owned(),
        ));
        Action::Continue
    }

    fn edit_selected(&mut self) -> Action {
        let Some(conn) = self.selected_connection().cloned() else {
            return Action::Continue;
        };

        if !conn.is_saved() {
            self.status_message = Some("Only saved profiles can be edited.".into());
            return Action::Continue;
        }

        if self.demo_mode {
            let profile = demo_profile_from_connection(&conn);
            if !profile.is_editable() {
                self.status_message = Some("This connection type cannot be edited.".into());
                return Action::Continue;
            }
            self.connection_editor = Some(ConnectionEditor::edit(
                conn.uuid.clone(),
                conn.label().to_owned(),
                profile,
                self.vpn_choices(),
            ));
            return Action::Continue;
        }

        Action::EditConnection(conn.uuid)
    }

    fn open_vpn_add_menu(&mut self) {
        self.open_vpn_add_menu_with(netman_core::vpn_plugins::list_installed_plugins());
    }

    /// Open the VPN menu for `plugins`, the installed NM VPN plugins. Only
    /// demo mode fills an empty list with a sample entry: outside it, a
    /// plugin that isn't installed can't create a working connection.
    fn open_vpn_add_menu_with(
        &mut self,
        mut plugins: Vec<netman_core::vpn_plugins::VpnPluginInfo>,
    ) {
        if plugins.is_empty() && self.demo_mode {
            plugins = demo_vpn_plugins();
        }
        if plugins.is_empty() {
            self.status_message = Some("No VPN plugins installed.".into());
            return;
        }
        self.vpn_add_menu = Some(VpnAddMenu {
            plugins,
            selected: 0,
        });
    }

    fn open_vpn_manual_editor(&mut self, plugin: &netman_core::vpn_plugins::VpnPluginInfo) {
        self.connection_editor = Some(ConnectionEditor::new_add(
            plugin.label.clone(),
            ConnectionProfile::Vpn(VpnProfile {
                name: plugin.label.clone(),
                service_type: plugin.service_type.clone(),
                ..VpnProfile::default()
            }),
            self.vpn_choices(),
        ));
    }

    fn open_add_connection_menu(&mut self) -> Action {
        if self.demo_mode {
            self.add_connection_menu = Some(AddConnectionMenu::new());
            return Action::Continue;
        }
        if !self.networking_enabled {
            self.status_message = Some("Networking is disabled.".into());
            return Action::Continue;
        }
        self.add_connection_menu = Some(AddConnectionMenu::new());
        Action::Continue
    }

    fn open_new_connection_editor(&mut self, kind: NewConnectionKind) {
        let profile = blank_profile_for(kind);
        let title = kind.label().to_owned();
        self.connection_editor = Some(ConnectionEditor::new_add(
            title,
            profile,
            self.vpn_choices(),
        ));
    }

    #[cfg(feature = "mobile")]
    fn maybe_show_pin_prompt(&mut self) {
        if self.pin_unlock_prompt.is_some() {
            return;
        }
        for item in &self.items {
            let ListItem::Connection(conn) = item else {
                continue;
            };
            if let ConnectionKind::Modem(modem) = &conn.kind
                && modem.sim_locked
            {
                self.pin_unlock_prompt = Some(PinUnlockPrompt::new(conn.label().to_owned()));
                return;
            }
        }
    }

    /// Whether a periodic scan makes sense now: NM is live and Wi-Fi is on.
    fn wants_auto_scan(&self) -> bool {
        !self.demo_mode && self.networking_enabled && self.wireless_enabled
    }

    /// Finish a requested scan once NM's `LastScan` differs from the value at
    /// the request (or can't be read, as on NM before 1.12).
    fn note_last_scan(&mut self, last_scan: Option<i64>) {
        let Some(before) = self.scan_pending else {
            return;
        };
        if last_scan.is_some_and(|now| now == before) {
            return;
        }
        self.scan_pending = None;
        if self.status_message.as_deref() == Some(SCANNING) {
            self.status_message = None;
        }
    }

    /// Clears a status that said something was under way, once NetworkManager reports a change.
    pub fn clear_inflight_status(&mut self) {
        if self
            .status_message
            .as_deref()
            .is_some_and(is_inflight_status)
        {
            self.status_message = None;
        }
    }
}

const SCANNING: &str = "Scanning…";

/// Returns `true` for transient connect/disconnect status messages.
fn is_inflight_status(message: &str) -> bool {
    matches!(message, "Activating…" | "Deactivating…")
}

// ── List building helpers ─────────────────────────────────────────────────────

fn build_list_items(connections: Vec<Connection>) -> Vec<ListItem> {
    let mut wifi: Vec<Connection> = Vec::new();
    let mut ethernet: Vec<Connection> = Vec::new();
    let mut vpn: Vec<Connection> = Vec::new();
    #[cfg(feature = "mobile")]
    let mut mobile: Vec<Connection> = Vec::new();
    let mut other: Vec<Connection> = Vec::new();

    for c in connections {
        match &c.kind {
            ConnectionKind::Wifi(_) => wifi.push(c),
            ConnectionKind::Ethernet => ethernet.push(c),
            ConnectionKind::Vpn(_) => vpn.push(c),
            #[cfg(feature = "mobile")]
            ConnectionKind::Modem(_) => mobile.push(c),
            _ => other.push(c),
        }
    }

    wifi.sort_by(|a, b| {
        b.is_active()
            .cmp(&a.is_active())
            .then_with(|| {
                netman_core::connection::wifi_strength(b)
                    .cmp(&netman_core::connection::wifi_strength(a))
            })
            .then_with(|| a.label().cmp(b.label()))
    });

    #[cfg(feature = "mobile")]
    mobile.sort_by(|a, b| {
        b.is_active()
            .cmp(&a.is_active())
            .then_with(|| {
                netman_core::connection::modem_strength(b)
                    .cmp(&netman_core::connection::modem_strength(a))
            })
            .then_with(|| a.label().cmp(b.label()))
    });

    let mut items = Vec::new();

    items.push(ListItem::Header("Wi-Fi".into()));
    items.extend(wifi.into_iter().map(|c| ListItem::Connection(Box::new(c))));
    items.push(ListItem::HiddenWifiConnect);
    if !ethernet.is_empty() {
        items.push(ListItem::Header("Ethernet".into()));
        items.extend(
            ethernet
                .into_iter()
                .map(|c| ListItem::Connection(Box::new(c))),
        );
    }
    if !vpn.is_empty() {
        items.push(ListItem::Header("VPN".into()));
        items.extend(vpn.into_iter().map(|c| ListItem::Connection(Box::new(c))));
    }
    #[cfg(feature = "mobile")]
    if !mobile.is_empty() {
        items.push(ListItem::Header("Mobile".into()));
        items.extend(
            mobile
                .into_iter()
                .map(|c| ListItem::Connection(Box::new(c))),
        );
    }
    if !other.is_empty() {
        items.push(ListItem::Header("Other".into()));
        items.extend(other.into_iter().map(|c| ListItem::Connection(Box::new(c))));
    }

    items
}

// Expose ConnectionsScreen state to the ui module without making all fields pub(crate).
impl ConnectionsScreen {
    /// The connection under the cursor, if any.
    pub fn selected_conn(&self) -> Option<&Connection> {
        self.selected_connection()
    }

    /// Whether the cursor is on the hidden-network entry.
    pub fn selected_hidden_wifi(&self) -> bool {
        matches!(self.selected_list_item(), Some(ListItem::HiddenWifiConnect))
    }

    fn vpn_choices(&self) -> Vec<(String, String)> {
        self.items
            .iter()
            .filter_map(|item| item.as_connection())
            .filter(|conn| conn.saved && matches!(conn.kind, ConnectionKind::Vpn(_)))
            .map(|conn| (conn.uuid.clone(), conn.id.clone()))
            .collect()
    }
}
