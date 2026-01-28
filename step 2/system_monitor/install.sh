#!/bin/bash

set -e

echo "Building System Monitor..."
cargo build --release

echo "Stripping binary..."
strip target/release/system_monitor

echo "Installing binary..."
sudo cp target/release/system_monitor /usr/local/bin/

echo "Installing icon..."
sudo mkdir -p /usr/share/icons/hicolor/128x128/apps
sudo mkdir -p /usr/share/icons/hicolor/scalable/apps
sudo cp resources/system-monitor.svg /usr/share/icons/hicolor/scalable/apps/
if [ -f resources/system-monitor.png ]; then
    sudo cp resources/system-monitor.png /usr/share/icons/hicolor/128x128/apps/
else
    echo "PNG icon not found, only SVG will be installed"
fi

echo "Installing desktop entry..."
sudo cp resources/system-monitor.desktop /usr/share/applications/

echo "Updating desktop database..."
sudo update-desktop-database

echo "Updating icon cache..."
sudo gtk-update-icon-cache /usr/share/icons/hicolor/ -f

echo ""
echo "✓ Installation complete!"
echo ""
echo "You can now:"
echo "  1. Find 'System Monitor' in your applications menu"
echo "  2. Run from terminal: system_monitor"
echo ""
echo "Note: For temperature sensors, you may need to run with sudo"