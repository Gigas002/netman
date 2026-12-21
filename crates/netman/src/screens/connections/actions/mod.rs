// SPDX-License-Identifier: GPL-3.0-only

//! Carrying out what the keys ask for: each action through the `Network` port (none in
//! demo mode), its result on the screen.

use anyhow::Result;
use netman_core::Network;
use netman_core::connection::WifiSecurity;
use tracing::{debug, instrument};

use super::{Action, ConnectionEditor, ConnectionsScreen, EditorMode, build_list_items};

impl ConnectionsScreen {
    /// Carry out an action returned by `handle_key` (anything but `Quit`).
    pub async fn perform(&mut self, network: Option<&dyn Network>, action: Action) {
        match action {
            Action::Quit | Action::Continue => {}
            Action::Activate(uuid) => self.on_activate(network, &uuid).await,
            Action::Deactivate(uuid) => self.on_deactivate(network, &uuid).await,
            Action::Scan => self.on_scan(network).await,
            Action::ToggleNetworking => self.on_toggle_networking(network).await,
            Action::ToggleWireless => self.on_toggle_wireless(network).await,
            Action::ConnectUnsaved {
                ssid,
                security,
                password,
                hidden,
            } => {
                self.on_connect_unsaved(network, ssid, security, password, hidden)
                    .await
            }
            Action::EditConnection(uuid) => self.on_edit_connection(network, uuid).await,
            Action::SaveConnection => self.on_save_connection(network).await,
            Action::ImportVpn {
                plugin_name,
                path,
                activate,
            } => {
                self.on_import_vpn(network, plugin_name, path, activate)
                    .await
            }
            Action::DeleteConnection(uuid) => self.on_delete_connection(network, uuid).await,
            #[cfg(feature = "mobile")]
            Action::UnlockSim { pin } => self.on_unlock_sim(network, pin).await,
        }
    }

    /// Reads everything shown from `network`; nothing in demo mode or without one.
    #[instrument(skip(self, network))]
    pub async fn refresh(&mut self, network: Option<&dyn Network>) -> Result<()> {
        if self.demo_mode {
            return Ok(());
        }

        if let Some(nm) = network {
            self.nm_state = nm.state().await?;
            self.networking_enabled = nm.networking_enabled().await.unwrap_or(true);
            self.wireless_enabled = nm.wireless_enabled().await.unwrap_or(true);
            let connections = nm.connections().await?;
            let last_scan = match self.scan_pending {
                Some(_) => Some(nm.last_scan().await.ok()),
                None => None,
            };
            self.set_items(build_list_items(connections));
            if let Some(last_scan) = last_scan {
                self.note_last_scan(last_scan);
            }
            debug!(state = ?self.nm_state, items = self.items.len(), "refreshed");
            #[cfg(feature = "mobile")]
            self.maybe_show_pin_prompt();
        }

        Ok(())
    }

    async fn on_delete_connection(&mut self, network: Option<&dyn Network>, uuid: String) {
        if self.demo_mode {
            self.delete_confirm_prompt = None;
            self.status_message = Some("Demo mode — delete not available".into());
            return;
        }

        if let Some(nm) = network {
            match nm.delete_connection(&uuid).await {
                Ok(()) => {
                    self.delete_confirm_prompt = None;
                    self.status_message = Some("Connection deleted.".into());
                    let _ = self.refresh(network).await;
                }
                Err(e) => {
                    if let Some(prompt) = &mut self.delete_confirm_prompt {
                        prompt.error = Some(e.to_string());
                    }
                }
            }
        }
    }

    async fn on_edit_connection(&mut self, network: Option<&dyn Network>, uuid: String) {
        if let Some(nm) = network {
            match nm.connection_profile(&uuid).await {
                Ok(profile) => {
                    if !profile.is_editable() {
                        self.status_message = Some("This connection type cannot be edited.".into());
                        return;
                    }
                    let title = self
                        .selected_connection()
                        .map(|c| c.label().to_owned())
                        .unwrap_or_else(|| uuid.clone());
                    self.connection_editor = Some(ConnectionEditor::edit(
                        uuid,
                        title,
                        profile,
                        self.vpn_choices(),
                    ));
                }
                Err(e) => self.status_message = Some(format!("Load failed: {e}")),
            }
        }
    }

    async fn on_save_connection(&mut self, network: Option<&dyn Network>) {
        let Some(editor) = &mut self.connection_editor else {
            return;
        };
        editor.sync_all_text();

        if self.demo_mode {
            self.connection_editor = None;
            self.status_message = Some("Demo mode — save not available".into());
        } else {
            if let Some(nm) = network {
                let result = match editor.mode {
                    EditorMode::Edit => {
                        let uuid = editor.uuid.clone().expect("edit mode requires uuid");
                        let profile = editor.profile.clone();
                        nm.update_connection_profile(&uuid, &profile)
                            .await
                            .map(|()| uuid)
                    }
                    EditorMode::New => {
                        let profile = editor.profile.clone();
                        let activate = editor.activate_on_save;
                        nm.add_connection_profile(&profile, activate).await
                    }
                };
                match result {
                    Ok(_) => {
                        let activating = editor.mode == EditorMode::New && editor.activate_on_save;
                        self.connection_editor = None;
                        self.status_message = Some(if activating {
                            "Connection saved. Activating…".into()
                        } else {
                            "Connection saved.".into()
                        });
                        let _ = self.refresh(network).await;
                    }
                    Err(e) => {
                        if let Some(ed) = &mut self.connection_editor {
                            ed.error = Some(e.to_string());
                        }
                    }
                }
            }
        }
    }

    async fn on_import_vpn(
        &mut self,
        network: Option<&dyn Network>,
        plugin_name: String,
        path: String,
        activate: bool,
    ) {
        if self.demo_mode {
            self.vpn_import_prompt = None;
            self.status_message = Some("Demo mode — import not available".into());
            return;
        }

        if let Some(nm) = network {
            match nm.import_vpn(&plugin_name, &path, activate).await {
                Ok(_) => {
                    self.vpn_import_prompt = None;
                    self.status_message = Some(if activate {
                        "VPN imported. Activating…".into()
                    } else {
                        "VPN imported.".into()
                    });
                    let _ = self.refresh(network).await;
                }
                Err(e) => {
                    if let Some(prompt) = &mut self.vpn_import_prompt {
                        prompt.error = Some(e.to_string());
                    }
                }
            }
        }
    }

    async fn on_activate(&mut self, network: Option<&dyn Network>, uuid: &str) {
        if let Err(e) = self.activate(network, uuid).await {
            self.status_message = Some(format!("Activation failed: {e}"));
        }
    }

    #[cfg(feature = "mobile")]
    async fn on_unlock_sim(&mut self, network: Option<&dyn Network>, pin: String) {
        if self.demo_mode {
            self.pin_unlock_prompt = None;
            self.status_message = Some("Demo mode — SIM unlock not available".into());
            return;
        }

        if let Some(nm) = network {
            match nm.send_sim_pin(&pin).await {
                Ok(()) => {
                    self.pin_unlock_prompt = None;
                    self.status_message = Some("SIM unlocked.".into());
                    let _ = self.refresh(network).await;
                }
                Err(e) => {
                    if let Some(prompt) = &mut self.pin_unlock_prompt {
                        prompt.error = Some(e.to_string());
                    }
                }
            }
        }
    }

    async fn on_deactivate(&mut self, network: Option<&dyn Network>, uuid: &str) {
        if let Err(e) = self.deactivate(network, uuid).await {
            self.status_message = Some(format!("Deactivation failed: {e}"));
        }
    }

    async fn on_scan(&mut self, network: Option<&dyn Network>) {
        if self.demo_mode {
            self.status_message = Some("Demo mode — scan not available".into());
            return;
        }

        if !self.wireless_enabled {
            self.status_message = Some("Wi-Fi is disabled.".into());
        } else {
            if let Some(nm) = network {
                // Don't wait for the scan: refreshes pick up new networks, and
                // the status clears once NM's LastScan moves.
                let before = nm.last_scan().await.unwrap_or(-1);
                match nm.request_wifi_scan().await {
                    Ok(()) => self.scan_pending = Some(before),
                    Err(e) => self.status_message = Some(format!("Scan failed: {e}")),
                }
            }
        }
    }

    /// A periodic scan: no status message, and a refused request (NM rate
    /// limits scans) is only logged.
    pub async fn on_auto_scan(&mut self, network: Option<&dyn Network>) {
        if self.wants_auto_scan()
            && let Some(nm) = network
            && let Err(e) = nm.request_wifi_scan().await
        {
            debug!(error = %e, "automatic scan not started");
        }
    }

    async fn on_toggle_networking(&mut self, network: Option<&dyn Network>) {
        if self.demo_mode {
            self.status_message = Some("Demo mode — toggle not available".into());
        } else {
            if let Some(nm) = network {
                let enabled = !self.networking_enabled;
                match nm.set_networking_enabled(enabled).await {
                    Ok(()) => {
                        self.networking_enabled = enabled;
                        self.status_message = Some(if enabled {
                            "Networking enabled.".into()
                        } else {
                            "Networking disabled.".into()
                        });
                        let _ = self.refresh(network).await;
                    }
                    Err(e) => self.status_message = Some(format!("Toggle failed: {e}")),
                }
            }
        }
    }

    async fn on_toggle_wireless(&mut self, network: Option<&dyn Network>) {
        if self.demo_mode {
            self.status_message = Some("Demo mode — toggle not available".into());
        } else {
            if let Some(nm) = network {
                let enabled = !self.wireless_enabled;
                match nm.set_wireless_enabled(enabled).await {
                    Ok(()) => {
                        self.wireless_enabled = enabled;
                        self.status_message = Some(if enabled {
                            "Wi-Fi enabled.".into()
                        } else {
                            "Wi-Fi disabled.".into()
                        });
                        let _ = self.refresh(network).await;
                    }
                    Err(e) => self.status_message = Some(format!("Toggle failed: {e}")),
                }
            }
        }
    }

    async fn on_connect_unsaved(
        &mut self,
        network: Option<&dyn Network>,
        ssid: String,
        security: WifiSecurity,
        password: Option<String>,
        hidden: bool,
    ) {
        if self.demo_mode {
            self.password_prompt = None;
            self.hidden_network_prompt = None;
            self.status_message = Some("Demo mode — connect not available".into());
            return;
        }

        if let Some(nm) = network {
            match nm
                .add_and_activate_wifi(&ssid, security, password.as_deref(), hidden)
                .await
            {
                Ok(()) => {
                    self.password_prompt = None;
                    self.hidden_network_prompt = None;
                    self.status_message = Some("Activating…".into());
                }
                Err(e) => {
                    if hidden {
                        if let Some(prompt) = &mut self.hidden_network_prompt {
                            prompt.error = Some(e.to_string());
                        }
                    } else if password.is_some() {
                        if let Some(prompt) = &mut self.password_prompt {
                            prompt.error = Some(e.to_string());
                        }
                    } else {
                        self.password_prompt = None;
                        self.status_message = Some(format!("Connection failed: {e}"));
                    }
                }
            }
        }
    }

    async fn activate(&self, network: Option<&dyn Network>, uuid: &str) -> netman_core::Result<()> {
        let Some(nm) = network else {
            return Ok(());
        };
        nm.activate(uuid).await
    }

    async fn deactivate(
        &self,
        network: Option<&dyn Network>,
        uuid: &str,
    ) -> netman_core::Result<()> {
        let Some(nm) = network else {
            return Ok(());
        };
        nm.deactivate(uuid).await
    }
}
