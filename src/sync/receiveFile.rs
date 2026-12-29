use crate::manifest::compareManifest;
use colored::Color;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

// Init function
pub fn init() -> io::Result<()> {
    let listener = TcpListener::bind(format! {"0.0.0.0:{}", crate::PORT}).map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [RECEIVE_FILE] {}", E.to_string()),
            Color::Red,
        );
        io::Error::new(E.kind(), E.to_string())
    })?;

    // Debug Logs
    crate::DebugLog("Waiting for connection...", Color::BrightMagenta);
    crate::ThreadReady();

    for STREAM in listener.incoming() {
        let STREAM = STREAM?;

        STREAM.set_read_timeout(Some(Duration::from_secs(30)))?;

        std::thread::spawn(move || {
            if let Err(E) = handleClient(STREAM) {
                if E.kind() == io::ErrorKind::TimedOut || E.kind() == io::ErrorKind::WouldBlock {
                    crate::DebugLog("[TIMEOUT] Client exceeded read timeout", Color::Yellow);
                } else {
                    crate::DebugLog(
                        &format!("[ERROR] [RECEIVE_FILE] Error while handling client: {}", E),
                        Color::Red,
                    );
                }
            }
        });
    }

    Ok(())
}

// Handle client function
fn handleClient(mut tcp: TcpStream) -> io::Result<()> {
    // sizes Buff variable
    let mut sizeBuff = [0u8; 8];

    // Receiving MAGIC
    let MAGIC = crate::MAGIC.as_str();
    let mut signature = vec![0u8; MAGIC.as_bytes().len()];

    if let Err(E) = tcp.read_exact(&mut signature) {
        if E.kind() == io::ErrorKind::TimedOut || E.kind() == io::ErrorKind::WouldBlock {
            return Err(E);
        }

        crate::DebugLog(
            "Incoming traffic is not from BixSync or empty, dropping connection",
            Color::Red,
        );

        return Ok(());
    }

    if signature != MAGIC.as_bytes() {
        crate::DebugLog(
            "Incoming traffic is not from BixSync or mismatched client version, dropping connection",
            Color::Red,
        );

        return Ok(());
    }

    // Debug logs
    println!();

    crate::DebugLog(
        &format!("Received valid BixSync MAGIC with data: {}", MAGIC),
        Color::Yellow,
    );

    crate::DebugLog(
        &format!(
            "Started receiving file from client: {}",
            tcp.peer_addr().map_err(|E| {
                crate::DebugLog(
                    &format!("[ERROR] [RECEIVE_FILE] {}", E.to_string()),
                    Color::Red,
                );

                E
            })?
        ),
        Color::Yellow,
    );

    // Read files size
    tcp.read_exact(&mut sizeBuff)?;
    let SYNC_FILE_SIZE = u64::from_be_bytes(sizeBuff);
    crate::DebugLog(
        format!("Received file size: {} bytes", SYNC_FILE_SIZE).as_str(),
        Color::Green,
    );

    tcp.read_exact(&mut sizeBuff)?;
    let MANIFEST_FILE_SIZE = u64::from_be_bytes(sizeBuff);

    const MAX_MANIFEST_SIZE: u64 = 10 * 1024 * 1024;
    if MANIFEST_FILE_SIZE == 0 || MANIFEST_FILE_SIZE > MAX_MANIFEST_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Manifest size exceeds maximum allowed limit",
        ));
    }

    crate::DebugLog(
        format!("Received manifest size: {} bytes", MANIFEST_FILE_SIZE).as_str(),
        Color::Green,
    );

    // Check for avaliable space
    let SYNC_FOLDER_LOCATION_GETTER = match crate::SYNC_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "SYNC_FOLDER_LOCATION value not found",
            ));
        }
    };

    let AVAILABLE_DISK_SPACE_CHECK = fs2::available_space(SYNC_FOLDER_LOCATION_GETTER)?;

    if SYNC_FILE_SIZE
        .checked_add(MANIFEST_FILE_SIZE)
        .map_or(true, |X| X >= AVAILABLE_DISK_SPACE_CHECK)
    {
        return Err(io::Error::new(
            io::ErrorKind::StorageFull,
            "Not enough disk space",
        ));
    }

    // Read further data
    tcp.read_exact(&mut sizeBuff)?;
    let SYNC_FILE_NAME_SIZE = u64::from_be_bytes(sizeBuff);

    tcp.read_exact(&mut sizeBuff)?;
    let MANIFEST_FILE_NAME_SIZE = u64::from_be_bytes(sizeBuff);

    // Validate filename sizes (4 KiB maximum)
    const MAX_NAME_SIZE: u64 = 4096;

    if SYNC_FILE_NAME_SIZE == 0
        || MANIFEST_FILE_NAME_SIZE == 0
        || SYNC_FILE_NAME_SIZE > MAX_NAME_SIZE
        || MANIFEST_FILE_NAME_SIZE > MAX_NAME_SIZE
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "File name exceeds maximum allowed size of 4 KiB",
        ));
    }

    // Debug Logs
    crate::DebugLog(
        format!("Received file name size: {} bytes", SYNC_FILE_NAME_SIZE).as_str(),
        Color::Green,
    );

    crate::DebugLog(
        format!(
            "Received manifest name size: {} bytes",
            MANIFEST_FILE_NAME_SIZE
        )
        .as_str(),
        Color::Green,
    );

    // Receive file names
    let mut syncFileNameBuff = vec![0u8; SYNC_FILE_NAME_SIZE as usize];
    let mut manifestFileNameBuff = vec![0u8; MANIFEST_FILE_NAME_SIZE as usize];

    tcp.read_exact(&mut syncFileNameBuff)?;
    crate::DebugLog(
        format!(
            "Received file name: {}",
            String::from_utf8_lossy(&syncFileNameBuff)
        )
        .as_str(),
        Color::Green,
    );
    tcp.read_exact(&mut manifestFileNameBuff)?;
    crate::DebugLog(
        format!(
            "Received manifest name: {}",
            String::from_utf8_lossy(&manifestFileNameBuff)
        )
        .as_str(),
        Color::Green,
    );

    let SYNC_FILE_NAME = String::from_utf8(syncFileNameBuff)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let MANIFEST_FILE_NAME = String::from_utf8(manifestFileNameBuff)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // Validate manifest file name
    if !crate::ManifestNameValidator(&MANIFEST_FILE_NAME) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Invalid manifest filename",
        ));
    }

    // Path validator for sync file and manifest file
    let SYNC_FILE_PATH = PathBuf::from(SYNC_FOLDER_LOCATION_GETTER).join(format!(
        "{}.bixsync",
        SYNC_FILE_NAME.trim_start_matches("/")
    ));

    let RENAME_SYNC_FILE_PATH = PathBuf::from(SYNC_FOLDER_LOCATION_GETTER)
        .join(format!("{}", SYNC_FILE_NAME.trim_start_matches("/")));

    let CONFIG_FOLDER_LOCATION_GETTER = match crate::CONFIG_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "CONFIG_FOLDER_LOCATION value not found",
            ));
        }
    };

    let INCOMING_MANIFEST_FILE_PATH = PathBuf::from(CONFIG_FOLDER_LOCATION_GETTER).join(format!(
        "{}_{}.bixsync",
        MANIFEST_FILE_NAME,
        SYNC_FILE_NAME
            .trim_start_matches('/')
            .replace('/', "_")
            .replace(' ', "_")
    ));

    if !crate::PathValidator(&SYNC_FILE_PATH) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Parent treversal not allowed!",
        ));
    }

    if !crate::PathValidator(&RENAME_SYNC_FILE_PATH) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Parent treversal not allowed!",
        ));
    }

    if !crate::PathValidator(&INCOMING_MANIFEST_FILE_PATH) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Parent treversal not allowed!",
        ));
    }

    // Receive manifest file
    let mut incomingManifestFile = File::create(&INCOMING_MANIFEST_FILE_PATH)?;
    crate::DebugLog("Manifest file created", Color::BrightWhite);

    if let Err(E) = receiveFile(&mut tcp, &mut incomingManifestFile, MANIFEST_FILE_SIZE) {
        drop(incomingManifestFile);
        let _ = fs::remove_file(&INCOMING_MANIFEST_FILE_PATH);
        return Err(E);
    }

    crate::DebugLog("Manifest file received & saved", Color::Green);
    drop(incomingManifestFile);

    let mut incomingManifestFile = match File::open(&INCOMING_MANIFEST_FILE_PATH) {
        Ok(f) => f,
        Err(E) => {
            let _ = fs::remove_file(&INCOMING_MANIFEST_FILE_PATH);
            return Err(E);
        }
    };

    // Comparing manifest
    match compareManifest(&mut incomingManifestFile, SYNC_FILE_NAME.to_string()) {
        // Receive sync file
        Ok(_) => {
            // Debug logs
            crate::DebugLog("Current manifest outdated... syncing", Color::Green);

            if let Some(parent) = SYNC_FILE_PATH.parent() {
                fs::create_dir_all(parent)?;
            }

            let mut syncFile = File::create(&SYNC_FILE_PATH)?;

            // Receive sync file
            if let Err(E) = receiveFile(&mut tcp, &mut syncFile, SYNC_FILE_SIZE) {
                drop(syncFile);
                let _ = fs::remove_file(&SYNC_FILE_PATH);
                return Err(E);
            }
            drop(syncFile);

            crate::DebugLog("Sync file received & saved", Color::Green);

            // Deleting manifest file & renaming file to original
            fs::remove_file(INCOMING_MANIFEST_FILE_PATH)?;

            // Setting it to ignore file sync
            crate::IgnoreFileSync
                .lock()
                .map_err(|E| {
                    crate::DebugLog(
                        &format!("[ERROR] [RECEIVE_FILE] {}", E.to_string()),
                        Color::Red,
                    );
                    io::Error::other(E.to_string())
                })?
                .push(SYNC_FILE_NAME.to_string());

            fs::rename(SYNC_FILE_PATH, RENAME_SYNC_FILE_PATH)?;

            // Debug logs
            crate::DebugLog("Cleanup completed", Color::Yellow);
            println!();
        }
        Err(E) => {
            // Debug logs
            crate::DebugLog("Failed to compare manifest", Color::Red);

            tcp.shutdown(Shutdown::Both)?;

            // Deleting files
            fs::remove_file(INCOMING_MANIFEST_FILE_PATH)?;

            // Debug logs
            crate::DebugLog(&format!("Failed to compare manifest: {E}"), Color::Red);
            println!();

            return Err(E);
        }
    }

    Ok(())
}

// Receive file function
fn receiveFile(tcp: &mut TcpStream, file: &mut File, SIZE: u64) -> io::Result<()> {
    let mut remaining = SIZE;
    let mut buf = [0u8; 4096];

    const MAX_RETRIES: u32 = 12;
    let mut retries: u32 = 0;

    while remaining > 0 {
        let TO_READ = std::cmp::min(remaining, buf.len() as u64) as usize;

        match tcp.read(&mut buf[..TO_READ]) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "connection closed while receiving file",
                ));
            }

            Ok(ITER) => {
                file.write_all(&buf[..ITER])?;
                remaining = remaining.saturating_sub(ITER as u64);

                retries = 0;
            }

            Err(E) if E.kind() == io::ErrorKind::Interrupted => {
                continue;
            }

            Err(E)
                if E.kind() == io::ErrorKind::TimedOut || E.kind() == io::ErrorKind::WouldBlock =>
            {
                retries = retries.saturating_add(1);

                if retries >= MAX_RETRIES {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Maximum read retries exceeded",
                    ));
                }

                continue;
            }

            Err(E) => return Err(E),
        }
    }

    Ok(())
}
