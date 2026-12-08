# BixSync

A lightweight, peer-to-peer local network folder based file synchronization tool written in Rust. BixSync automatically discovers other devices on the same LAN or network and keeps a shared folder in sync across all of them in real time.

[![GitHub Release](https://img.shields.io/github/v/release/BIGBEASTISHANK/BixSync?style=flat-square)](https://github.com/BIGBEASTISHANK/BixSync/releases)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue?style=flat-square)](./COPYING)

---

> [!IMPORTANT]
> **AI Use Declaration**
> 
> AI was used strictly for analysis and debugging. The entire codebase was written by a human developer, with no AI-generated code copied or pasted.

---

## Features

- **Automatic Peer Discovery** - Broadcasts and listens on the local network to find other devices running BixSync with zero manual IP configuration.
- **Real-Time File Watching** - Monitors your sync folder for file changes and propagates updates immediately.
- **Manifest Tracking** - Maintains a local manifest to keep track of synced files.
- **Fast & Lightweight** - Built in Rust with minimal dependencies and compiled to a single native executable.

---

## How It Works

![Working Pipeline](./BixSync%20Pipeline.drawio.png)

---

## Getting Started

### Option 1: Download Pre-built Executable (Recommended)

1. Go to the [Releases](https://github.com/BIGBEASTISHANK/BixSync/releases) page.
2. Download the latest executable for your platform.
3. Run the executable on each device connected to the same local network.

### Option 2: Build from Source

**Prerequisites:** [Rust](https://www.rust-lang.org/tools/install) (edition 2024)

1. Clone the repository:
   ```bash
   git clone https://github.com/BIGBEASTISHANK/BixSync.git
   cd BixSync
   ```
2. Run BixSync:
   ```bash
   cargo run
   ```
   Or build a release binary:
   ```bash
   cargo build --release
   ```
3. Edit or add files in your sync folder - changes will automatically sync to all other devices on the same network running BixSync.

---

## Project Structure

```text
src/
├── main.rs                # Entry point; spawns discovery, watcher, and sync threads
├── lib.rs                 # Shared configuration and logging utilities
├── manifest.rs            # Local file manifest management
├── folderWatcher.rs       # Filesystem event monitoring
├── peers/
│   ├── broadcaster.rs     # Announces this device on the local network
│   └── discoveryListener.rs # Listens for peer announcements
└── sync/
    ├── sendFile.rs        # Outbound file transfer
    └── receiveFile.rs     # Inbound file transfer
```

---

## License

This project is licensed under the GNU General Public License v3.0 - see the [COPYING](./COPYING) file for details.
