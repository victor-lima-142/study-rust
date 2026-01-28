# System Monitor

A real-time system monitoring application for Linux with GUI interface.

## Features

- CPU temperature monitoring
- Memory usage with visual progress bar
- Swap memory information
- Process count
- Auto-refresh every 2 seconds

## Prerequisites

Install GTK4 development libraries:

```bash
sudo apt-get update
sudo apt-get install libgtk-4-dev build-essential
```

Install Rust (if not already installed):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Installation

```bash
cd system_monitor
cargo build --release
```

## Installation as System Application

Install the application system-wide with icon and desktop entry:

```bash
./install.sh
```

After installation, you can:
- Launch from your applications menu (search for "System Monitor")
- Run from terminal: `system_monitor`

## Uninstall

```bash
./uninstall.sh
```

## Running Without Installation

```bash
./target/release/system_monitor
```

For temperature sensors, you may need to run with sudo:

```bash
sudo system_monitor
```

## Temperature Sensors Setup

If temperature sensors are not detected, install and configure lm-sensors:

```bash
sudo apt-get install lm-sensors
sudo sensors-detect
```

## Project Structure

```
system_monitor/
├── Cargo.toml
├── README.md
├── install.sh              (Installation script)
├── uninstall.sh            (Uninstallation script)
├── resources/
│   ├── system-monitor.svg      (Application icon)
│   └── system-monitor.desktop  (Desktop entry)
└── src/
    ├── main.rs        (Application entry point)
    ├── ui.rs          (GTK4 user interface)
    └── monitor.rs     (System data collection)
```

## Building for Distribution

```bash
cargo build --release
strip target/release/system_monitor
```

The executable will be in `target/release/system_monitor`