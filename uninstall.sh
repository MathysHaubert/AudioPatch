#!/bin/bash

SERVICE_NAME="audio-patch.service"
BINARY_NAME="audio-patch"
INSTALL_DIR="$HOME/.local/bin"

systemctl --user stop "$SERVICE_NAME"
systemctl --user disable "$SERVICE_NAME"

rm "$HOME/.config/systemd/user/$SERVICE_NAME"

rm "$INSTALL_DIR/$BINARY_NAME"

systemctl --user daemon-reload

echo "Uninstall complete."