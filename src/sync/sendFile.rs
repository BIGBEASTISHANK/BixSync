use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use colored::Color;

pub fn init(PATH: String, ipAddr: String) -> io::Result<()> {
    let mut syncfile = File::open(&PATH)?;
    let manifestFileData = {
        let _LOCK = crate::MANIFEST_LOCK
            .lock()
            .map_err(|_| io::Error::other("[SEND_FILE] Manifest mutex poisoned"))?;

        fs::read(crate::MANIFEST_FILE())?
    };

    let ADDR = format!("{}:{}", ipAddr, crate::PORT)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid address"))?;

    // TCP Connection with timeout
    let mut tcp = TcpStream::connect_timeout(&ADDR, Duration::from_secs(5))?;

    // Get file sizes
    let SYNC_SIZE = syncfile.metadata()?.len();
    let MANIFEST_SIZE = manifestFileData.len() as u64;

    let SYNC_FOLDER_LOCATION_GETTER = match crate::SYNC_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "SYNC_FOLDER_LOCATION value not found",
            ));
        }
    };

    let FILE_NAME = &PATH.replace(SYNC_FOLDER_LOCATION_GETTER, "")[1..];

    // Debug logs
    println!();
    crate::DebugLog(
        &format!("Started sending file to {}", ipAddr),
        Color::Yellow,
    );

    // Sending MAGIC
    let MAGIC = crate::MAGIC.as_str();
    tcp.write_all(MAGIC.as_bytes())?;
    crate::DebugLog(
        format!("Sent MAGIC with data: {}", MAGIC).as_str(),
        Color::Green,
    );

    // Send sizes first
    tcp.write_all(&SYNC_SIZE.to_be_bytes())?;
    crate::DebugLog(
        format!("Sent file size: {} bytes", SYNC_SIZE).as_str(),
        Color::Green,
    );
    tcp.write_all(&MANIFEST_SIZE.to_be_bytes())?;
    crate::DebugLog(
        format!("Sent manifest size: {} bytes", MANIFEST_SIZE).as_str(),
        Color::Green,
    );
    tcp.write_all(&FILE_NAME.len().to_be_bytes())?;
    crate::DebugLog(
        format!("Sent file name size: {} bytes", FILE_NAME.len()).as_str(),
        Color::Green,
    );
    tcp.write_all(&crate::MANIFEST_FILE_NAME.len().to_be_bytes())?;
    crate::DebugLog(
        format!(
            "Sent manifest name size: {} bytes",
            crate::MANIFEST_FILE().len()
        )
        .as_str(),
        Color::Green,
    );

    // Sending File names
    tcp.write_all(FILE_NAME.as_bytes())?;
    crate::DebugLog(
        format!("Sent file name: {}", FILE_NAME).as_str(),
        Color::Green,
    );
    tcp.write_all(crate::MANIFEST_FILE_NAME.as_bytes())?;
    crate::DebugLog(
        format!("Sent manifest name: {}", crate::MANIFEST_FILE_NAME).as_str(),
        Color::Green,
    );

    let mut buf = [0u8; 4096];

    // Send manifest file
    tcp.write_all(&manifestFileData)?;
    crate::DebugLog("Manifest file sent", Color::Green);

    // Send sync file
    loop {
        let ITER = syncfile.read(&mut buf)?;

        if ITER == 0 {
            break;
        }

        tcp.write_all(&buf[..ITER])?;
    }
    crate::DebugLog("Sync file sent", Color::Green);

    // Debug logs
    crate::DebugLog(&format!("Sending to {} completed", ipAddr), Color::Yellow);
    println!();

    Ok(())
}
