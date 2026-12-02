use std::time::Duration;

use tauri_plugin_flux_core::{FluxCore, FluxCoreContext, models::Protocol};

#[allow(dead_code)]
pub const TEST_URL: &str = "http://www.gstatic.com/generate_204";
#[allow(dead_code)]
pub const TIMEOUT: u32 = 3000;

pub fn flux_core() -> FluxCore {
    #[allow(clippy::unwrap_used)]
    dotenvy::dotenv().unwrap();
    let use_local_socket = std::env::var("MIHOMO_SOCKET").unwrap_or(String::from("0")) == "1";
    let request_timeout = Duration::from_secs(5);
    let socket_path = if use_local_socket {
        if cfg!(unix) {
            Some("/tmp/verge/verge-flux_core.sock".to_string())
            // Some("/tmp/clash-rs.sock".to_string())
        } else {
            Some(r"\\.\pipe\verge-flux_core".to_string())
            // Some(r"\\.\pipe\clash-rs".to_string())
        }
    } else {
        None
    };
    let protocol = if use_local_socket {
        Protocol::LocalSocket
    } else {
        Protocol::Http
    };
    #[allow(clippy::unwrap_used)]
    let client = FluxCoreContext::build_client(&protocol, socket_path.as_deref()).unwrap();
    if use_local_socket {
        println!("connect to flux_core by local socket");
        let ctx = FluxCoreContext::new(
            Protocol::LocalSocket,
            None,
            None,
            None,
            socket_path,
            request_timeout,
            client,
        );
        FluxCore::new(ctx)
    } else {
        println!("connect to flux_core by http");
        let ctx = FluxCoreContext::new(
            Protocol::Http,
            Some("127.0.0.1".into()),
            Some(9090),
            Some("0Zhf7izbK7IeXgpQeKzNQ".into()),
            socket_path,
            request_timeout,
            client,
        );
        FluxCore::new(ctx)
    }
}
