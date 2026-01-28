# Quick Start Guide

## Step 1: Install Dependencies

```bash
sudo apt-get update
sudo apt-get install libgtk-4-dev build-essential
```

## Step 2: Build the Application

```bash
cd system_monitor
cargo build --release
```

## Step 3: Install System-Wide

```bash
./install.sh
```

## Step 4: Launch

Find "System Monitor" in your applications menu or run:

```bash
system_monitor
```

## For Temperature Sensors

If you don't see CPU temperatures:

```bash
sudo apt-get install lm-sensors
sudo sensors-detect
sudo system_monitor
```

## Uninstall

```bash
./uninstall.sh
```