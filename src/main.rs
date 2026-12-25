#![allow(nonstandard_style)]

use bixsync::{folderWatcher, peers, sync, initializationChecks};
use clap::{Parser, ArgAction};
use colored::Color;
use std::{io, thread};

// BixSync CLI arguments
#[derive(Parser)]
#[command(
    name = "bixsync",
    version,
    about = "A lightweight, peer-to-peer local network file synchronization tool written in Rust. BixSync automatically discovers other devices on the same LAN and keeps a shared folder in sync across all of them in real time.",
    disable_help_flag = true,
    disable_version_flag = true,
    help_template = "\
BixSync {version}
{about}

USAGE:
    bixsync [OPTIONS]

OPTIONS:
{options}
"
)]

struct Cli {
    /// Display BixSync command reference
    #[arg(short = 'h', long = "help", action = ArgAction::Help)]
    help: Option<bool>,

    /// Display installed BixSync version
    #[arg(short = 'V', long = "version", action = ArgAction::Version)]
    version: Option<bool>,
}

fn main() -> io::Result<()> {
    // CLI Arguments
    let _CLI_ARGS = Cli::parse();

    // Initialization check
    bixsync::DebugLog(
        "Initialization Checks started...",
        Color::Yellow,
    );

    match initializationChecks::init() {
        Ok(_) => {bixsync::DebugLog("Initialization check successfull", Color::Green)},
        Err(E) => {
            bixsync::DebugLog(&format!("[ERROR] {}", E.to_string()), Color::Red);
            return Ok(());
        }
    }

    println!(); // New Line

    // Debug Logs
    bixsync::DebugLog(
        "Starting all required threads",
        Color::Yellow,
    );

    // Starting threads
    let BROADCASTER_THREAD = thread::spawn(peers::broadcaster::init);

    let DISCOVERY_LISTNER_THREAD = thread::spawn(peers::discoveryListener::init);

    let FOLDER_WATCHER_THREAD = thread::spawn(folderWatcher::init);

    let RECEIVE_FILE_THREAD = thread::spawn(sync::receiveFile::init);
    
    match BROADCASTER_THREAD.join() {
        Ok(_) => println!("[INFO] Broadcaster thread finished."),
        Err(_) => eprintln!("[ERROR] Broadcaster thread panicked."),
    }

    match DISCOVERY_LISTNER_THREAD.join() {
        Ok(_) => println!("[INFO] Discovery listener thread finished."),
        Err(_) => eprintln!("[ERROR] Discovery listener thread panicked."),
    }

    match FOLDER_WATCHER_THREAD.join() {
        Ok(_) => println!("[INFO] Folder watcher thread finished."),
        Err(_) => eprintln!("[ERROR] Folder watcher thread panicked."),
    }

    match RECEIVE_FILE_THREAD.join() {
        Ok(_) => println!("[INFO] Receive file thread finished."),
        Err(_) => eprintln!("[ERROR] Receive file thread panicked."),
    }

    loop {
        thread::park();
    }
}
