use std::{
    io::{self, Error},
    net::UdpSocket,
};

use colored::Color;

use crate::peers;

pub fn init() -> io::Result<()> {
    let mut peers = peers::LoadPears();

    let SOCKET = UdpSocket::bind(format!("0.0.0.0:{}", crate::PORT)).map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [DISCOVERY_LISTNER] {}", E.to_string()),
            Color::Red,
        );
        Error::new(E.kind(), E.to_string())
    })?;

    let mut buf = [0u8; 1024];

    // Debug Logs
    crate::DebugLog("UDP listener started", Color::BrightMagenta);
    crate::ThreadReady();

    let SELF_IP = crate::SelfIpAddr
        .as_ref()
        .map_err(|E| {
            crate::DebugLog(
                &format!("[ERROR] [DISCOVERY_LISTNER] {}", E.to_string()),
                Color::Red,
            );
            Error::new(E.kind(), E.to_string())
        })?
        .to_string();

    loop {
        let (SIZE, SENDER) = match SOCKET.recv_from(&mut buf) {
            Ok(X) => X,
            Err(E) => {
                crate::DebugLog(&format!("[ERROR] [DISCOVERY_LISTNER] {}", E), Color::Red);
                continue;
            }
        };

        let IP = SENDER.ip().to_string();

        // Ignoring self
        if IP == SELF_IP {
            continue;
        }

        let MSG = String::from_utf8_lossy(&buf[..SIZE]);

        if !MSG.contains("\"app\":\"bixsync\"") {
            // Debug Log
            crate::DebugLog("Incoming request is not from bixsync", Color::Red);
            continue;
        }

        let MAGIC = MSG
            .split("\"MAGIC\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");

        if MAGIC != crate::MAGIC.to_string() {
            // Debug log
            crate::DebugLog("Incoming request has missmatched version", Color::Red);

            if peers.contains(&IP) {
                peers.retain(|X| X != &IP.to_string());
                peers::SavePeers(&peers);

                // Debug Logs
                crate::DebugLog(
                    "Peer had missmatched version and was in peers.json, Removed succesfully",
                    Color::Yellow,
                );
                print!("");
            }
            continue;
        }

        if peers.contains(&IP) {
            continue;
        }

        // Debug Log
        crate::DebugLog(&format!("Discovered {} -> {}", IP, MSG), Color::Green);

        peers.push(IP);

        peers::SavePeers(&peers);
    }
}
