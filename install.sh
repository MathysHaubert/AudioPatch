#!/bin/bash

BINARY_NAME="audio-patch"
INSTALL_DIR="$HOME/.local/bin"
SERVICE_PATH="$HOME/.config/systemd/user/audio-patch.service"

cargo build --release

mkdir -p "$INSTALL_DIR"
cp "target/release/$BINARY_NAME" "$INSTALL_DIR/"

mkdir -p "$(dirname "$SERVICE_PATH")"
cat <<EOF > "$SERVICE_PATH"
[Unit]
Description=Audio Patch
After=graphical-session.target

[Service]
ExecStart=$INSTALL_DIR/$BINARY_NAME
Restart=always

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable audio-patch.service
systemctl --user restart audio-patch.service

echo "Done."