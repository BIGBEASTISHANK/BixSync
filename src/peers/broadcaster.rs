use std::{net::UdpSocket, thread, time::Duration};

use colored::Color;

pub fn init() {
    let SOCKET = UdpSocket::bind("0.0.0.0:0").unwrap();

    // Debug Logs
    crate::DebugLog("UDP broadcaster started", Color::BrightMagenta);
    crate::ThreadReady();

    SOCKET.set_broadcast(true).unwrap();

    loop {
        let MSG = format!(r#"{{"app":"bixsync","port":{},"MAGIC":"{}"}}"#, crate::PORT, crate::MAGIC.as_str());

        let _ = SOCKET.send_to(MSG.as_bytes(), format!("255.255.255.255:{}", crate::PORT));

        thread::sleep(Duration::from_secs(5));
    }
}
