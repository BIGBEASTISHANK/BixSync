# BixSync

A lightweight, peer-to-peer local network folder based file synchronization tool written in Rust. BixSync automatically discovers other devices on the same LAN or network and keeps a shared folder in sync across all of them in real time.

[![GitHub Release](https://img.shields.io/github/v/release/BIGBEASTISHANK/BixSync?style=flat-square)](https://github.com/BIGBEASTISHANK/BixSync/releases)
[![Downloads](https://img.shields.io/github/downloads/BIGBEASTISHANK/BixSync/total?style=flat-square&color=blue)](https://github.com/BIGBEASTISHANK/BixSync/releases)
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

## Benchmark: BixSync (v2.30.11) vs. Syncthing (v2.1.7)

Syncthing is feature-rich, but requires manual peer pairing and carries heavier runtime overhead. BixSync is built for instant, zero-setup LAN sync.

> [!NOTE]
> For more specification on benchmark visit product website and see respective section.

### Results

| Metric | BixSync | Syncthing | Comparison |
|---|---:|---:|---|
| **Total Elapsed Time (5,000 MiB)** | **35.312 s** | 146.954 s | **4.16× faster** |
| **Aggregate Effective Throughput** | **141.59 MiB/s** | 34.03 MiB/s | **4.16× higher** |
| **Average Time Per 500 MiB File** | **3.5312 s** | 14.6954 s | **~1/4 the time** |
| **Process RSS (Arch Sender)** | **2.97–3.11 MiB** | 33.62–35.81 MiB | **~11× smaller** |
| **Process RSS (Fedora Receiver)** | **2.73–2.84 MiB** | 30.72–30.78 MiB | **~11× smaller** |
| **SHA-256 Integrity Checks** | 10 / 10 passed | 10 / 10 passed | Tie (0 errors) |
| **Peer Setup** | **Zero config (auto-discovery)** | Manual device ID pairing | **Instant LAN** |

---

## Getting Started

### Option 1: Arch-based Distros (AUR)

Install [`bixsync-bin`](https://aur.archlinux.org/packages/bixsync-bin) using an AUR helper or manually:

- **With `paru`:**
  ```bash
  paru -S bixsync-bin
  ```
- **With `yay`:**
  ```bash
  yay -S bixsync-bin
  ```
- **Manual build:**
  ```bash
  git clone https://aur.archlinux.org/bixsync-bin.git
  cd bixsync-bin
  makepkg -si
  ```

Enable and start the user service:
```bash
systemctl --user enable --now bixsync.service
```

### Option 2: Fedora 43+ (COPR)

Enable the [`bigbeastishank/bixsync-bin`](https://copr.fedorainfracloud.org/coprs/bigbeastishank/bixsync-bin/) COPR repository and install BixSync:

```bash
sudo dnf install dnf-plugins-core
sudo dnf copr enable bigbeastishank/bixsync-bin
sudo dnf install bixsync
```

Enable and start the user service:
```bash
systemctl --user daemon-reload
systemctl --user enable --now bixsync.service
```

### Option 3: Other Linux Distros

You can download the pre-built binary directly from the [Releases](https://github.com/BIGBEASTISHANK/BixSync/releases) page, or install system-wide via `curl`:

```bash
sudo install -d /opt/bixsync /usr/local/bin /usr/share/pixmaps /usr/lib/systemd/user
sudo curl -fsSL https://github.com/BIGBEASTISHANK/BixSync/releases/latest/download/bixsync-linux-x86_64 -o /opt/bixsync/bixsync-linux-x86_64
sudo chmod 755 /opt/bixsync/bixsync-linux-x86_64
sudo ln -sf /opt/bixsync/bixsync-linux-x86_64 /usr/local/bin/bixsync
sudo curl -fsSL https://bixsync.vercel.app/BixSync.png -o /usr/share/pixmaps/bixsync.png
sudo curl -fsSL https://github.com/BIGBEASTISHANK/BixSync/releases/latest/download/bixsync.service -o /usr/lib/systemd/user/bixsync.service
```

Enable and start the user service:
```bash
systemctl --user daemon-reload
systemctl --user enable --now bixsync.service
```

To remove BixSync:
```bash
systemctl --user disable --now bixsync.service
sudo rm -rf /opt/bixsync /usr/local/bin/bixsync /usr/share/pixmaps/bixsync.png /usr/lib/systemd/user/bixsync.service
systemctl --user daemon-reload
```

### Option 4: Build from Source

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
