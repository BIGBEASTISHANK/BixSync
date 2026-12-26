use std::{io::{self, Error}, net::UdpSocket, thread, time::Duration};

use colored::Color;

pub fn init() -> io::Result<()> {
    let SOCKET = UdpSocket::bind("0.0.0.0:0").map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [BROADCASTER] {}", E.to_string()),
            Color::Red,
        );
        Error::new(E.kind(), E.to_string())
    })?;

    // Debug Logs
    crate::DebugLog("UDP broadcaster started", Color::BrightMagenta);
    crate::ThreadReady();

    SOCKET.set_broadcast(true).map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [BROADCASTER] {}", E.to_string()),
            Color::Red,
        );
        Error::new(E.kind(), E.to_string())
    })?;

    loop {
        let MSG = format!(r#"{{"app":"bixsync","port":{},"MAGIC":"{}"}}"#, crate::PORT, crate::MAGIC.as_str());

        let _ = SOCKET.send_to(MSG.as_bytes(), format!("255.255.255.255:{}", crate::PORT));

        thread::sleep(Duration::from_secs(5));
    }
}
