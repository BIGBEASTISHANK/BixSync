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

## Benchmark: BixSync vs. Syncthing

Syncthing is feature-rich, but requires manual peer pairing and carries heavier runtime overhead. BixSync is built for instant, zero-setup LAN sync.

### Test Bed & Methodology

- **Sender**: Arch Linux (`192.168.1.10`, `wlp128s20f3`)
- **Receiver**: Fedora Linux running in Oracle VirtualBox (`192.168.1.2`, `enp0s8`, Bridged Adapter)
- **Wireless Link**: 5 GHz Wi-Fi 5 (`802.11ac`, `5180 MHz`, `-62 dBm` signal)
- **Ping Latency**: `0.284 ms` minimum / `0.532 ms` average / `0.730 ms` maximum (`9/9` packets, `0%` packet loss)

#### iperf3 Host-to-VM Diagnostics

These measurements are between the Arch Linux host and Fedora VirtualBox VM. They are **not measurements of physical Wi-Fi throughput**.

| Test | Reported Rate | Transferred | Retransmissions |
|---|---:|---:|---:|
| Arch → Fedora (10 seconds) | `7.97 Gbits/sec` | `9.28 GBytes` | `63,013` |
| Arch → Fedora (reverse, 30 seconds) | `23.1 Gbits/sec` | `80.8 GBytes` | `0` |
| Arch → Fedora (4 parallel streams, 30 seconds) | `9.31 Gbits/sec` | `32.5 GBytes` | `288,775` |

**Host Wi-Fi Interface Counter Diagnostic (10-second iperf3 test):**

| Counter | Before | After | Difference |
|---|---:|---:|---:|
| RX bytes | `1,772,397,150` | `1,772,444,960` | `+47,810` |
| TX bytes | `1,123,127,289` | `1,123,216,760` | `+89,471` |
| **Total** | | | **`+137,281 bytes`** |

Despite iperf3 reporting `9.28 GBytes` transferred, the host Wi-Fi interface counters increased by only `137,281` bytes. This indicates that the measured host-to-VM traffic was not reflected as ordinary traffic on the host Wi-Fi interface. The exact packet path has not been conclusively established.

#### Workload & Benchmark Methodology

- **Total Workload**: `10 × 500 MiB` files (`5,000 MiB` / approximately `4.88 GiB`)
- **File Generation**: Python `os.urandom`, generated in `4 MiB` chunks, with `fsync` and sender-side SHA-256 hashing.
- **Stability Detection**: Receiver polls every `0.2 s` and requires 5 consecutive checks at the expected `500 MiB` file size.
- **Integrity Verification**: Receiver-side SHA-256 compared against sender-side hashes. All `10/10` files passed for both BixSync and Syncthing.
- **Hardware Sampling**: `psutil` sampling every `0.5 s`, with a `5 s` idle baseline.
- **Timing & Reporting**: End-to-end monotonic clock, starting before file generation and stopping after receiver-side verification and HTTP completion reporting (`:8765/report`).

**Timing Note:** Effective workload rate is calculated as total workload size divided by end-to-end completion time. The measurement includes file generation, synchronization activity, receiver-side verification, and completion reporting. It is not a direct measurement of network throughput.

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
