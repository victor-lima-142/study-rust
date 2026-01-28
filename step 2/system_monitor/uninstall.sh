#!/bin/bash

set -e

echo "Uninstalling System Monitor..."

echo "Removing binary..."
sudo rm -f /usr/local/bin/system_monitor

echo "Removing icons..."
sudo rm -f /usr/share/icons/hicolor/128x128/apps/system-monitor.png
sudo rm -f /usr/share/icons/hicolor/scalable/apps/system-monitor.svg

echo "Removing desktop entry..."
sudo rm -f /usr/share/applications/system-monitor.desktop

echo "Updating desktop database..."
sudo update-desktop-database

echo "Updating icon cache..."
sudo gtk-update-icon-cache /usr/share/icons/hicolor/ -f

echo ""
echo "✓ Uninstallation complete!"