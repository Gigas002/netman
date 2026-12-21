use std::sync::Mutex;

use super::*;
use crate::Error;

/// A network that answers every call with what it was given and records the writes.
#[derive(Default)]
struct Recorder {
    calls: Mutex<Vec<String>>,
}

impl Recorder {
    fn note(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl Network for Recorder {
    fn state(&self) -> Call<'_, NmState> {
        Box::pin(async { Ok(NmState::ConnectedGlobal) })
    }
    fn networking_enabled(&self) -> Call<'_, bool> {
        Box::pin(async { Ok(true) })
    }
    fn wireless_enabled(&self) -> Call<'_, bool> {
        Box::pin(async { Ok(false) })
    }
    fn set_networking_enabled(&self, enabled: bool) -> Call<'_, ()> {
        Box::pin(async move {
            self.note(format!("networking {enabled}"));
            Ok(())
        })
    }
    fn set_wireless_enabled(&self, enabled: bool) -> Call<'_, ()> {
        Box::pin(async move {
            self.note(format!("wireless {enabled}"));
            Ok(())
        })
    }
    fn connections(&self) -> Call<'_, Vec<Connection>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn request_wifi_scan(&self) -> Call<'_, ()> {
        Box::pin(async { Err(Error::DeviceNotFound("wifi".into())) })
    }
    fn last_scan(&self) -> Call<'_, i64> {
        Box::pin(async { Ok(7) })
    }
    fn activate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("activate {uuid}"));
            Ok(())
        })
    }
    fn deactivate<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("deactivate {uuid}"));
            Ok(())
        })
    }
    fn add_and_activate_wifi<'a>(
        &'a self,
        ssid: &'a str,
        _security: WifiSecurity,
        password: Option<&'a str>,
        hidden: bool,
    ) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("wifi {ssid} {password:?} {hidden}"));
            Ok(())
        })
    }
    fn connection_profile<'a>(&'a self, uuid: &'a str) -> Call<'a, ConnectionProfile> {
        Box::pin(async move { Err(Error::ConnectionNotFound(uuid.to_owned())) })
    }
    fn update_connection_profile<'a>(
        &'a self,
        uuid: &'a str,
        _profile: &'a ConnectionProfile,
    ) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("update {uuid}"));
            Ok(())
        })
    }
    fn add_connection_profile<'a>(
        &'a self,
        _profile: &'a ConnectionProfile,
        activate: bool,
    ) -> Call<'a, String> {
        Box::pin(async move {
            self.note(format!("add {activate}"));
            Ok("new".into())
        })
    }
    fn import_vpn<'a>(
        &'a self,
        plugin_name: &'a str,
        path: &'a str,
        activate: bool,
    ) -> Call<'a, String> {
        Box::pin(async move {
            self.note(format!("import {plugin_name} {path} {activate}"));
            Ok("vpn".into())
        })
    }
    fn delete_connection<'a>(&'a self, uuid: &'a str) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("delete {uuid}"));
            Ok(())
        })
    }
    #[cfg(feature = "mobile")]
    fn send_sim_pin<'a>(&'a self, pin: &'a str) -> Call<'a, ()> {
        Box::pin(async move {
            self.note(format!("pin {pin}"));
            Ok(())
        })
    }
}

/// Runs a future that never waits, without an async runtime.
fn ready<T>(call: Call<'_, T>) -> Result<T> {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut call = call;
    match call.as_mut().poll(&mut cx) {
        std::task::Poll::Ready(result) => result,
        std::task::Poll::Pending => panic!("the call waited"),
    }
}

#[test]
fn a_frontend_can_hold_any_network_behind_the_trait() {
    let recorder = Recorder::default();
    let network: &dyn Network = &recorder;
    assert_eq!(ready(network.state()).unwrap(), NmState::ConnectedGlobal);
    assert!(!ready(network.wireless_enabled()).unwrap());
    assert_eq!(ready(network.last_scan()).unwrap(), 7);
    ready(network.activate("u-1")).unwrap();
    ready(network.set_wireless_enabled(true)).unwrap();
    assert_eq!(
        ready(network.import_vpn("openvpn", "/x.ovpn", true)).unwrap(),
        "vpn"
    );
    assert!(matches!(
        ready(network.request_wifi_scan()),
        Err(Error::DeviceNotFound(_))
    ));
    assert_eq!(
        *recorder.calls.lock().unwrap(),
        [
            "activate u-1",
            "wireless true",
            "import openvpn /x.ovpn true"
        ]
    );
}
