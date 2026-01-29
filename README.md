## Dell XPS Audio Patch
A lightweight Rust daemon that fixes the audio "mute" bug on Dell XPS laptops (specifically Intel Alder Lake-P models) occurring after screen unlock on Linux/KDE.

## The Problem
On certain Dell XPS models, the ALSA mixer switches off several output channels (like rt1316 amplifiers) when the screen locks. Upon unlocking, KDE does not always restore these specific hardware switches, resulting in no sound despite the volume being up.

## The Solution
This program listens to the org.freedesktop.ScreenSaver D-Bus signal. Every time the screen is unlocked, it automatically:

- Connects to the ALSA mixer (hw:1).

- Iterates through specific audio targets.

- Force-enables the playback switches for:
  -  Speaker, Headphone, Headset
  -  rt1316-1, rt1316-2 (Hardware Amps)

## Installation
#### Prerequisites:

- Rust and Cargo

- ALSA development headers (libasound2-dev on Debian/Ubuntu)

#### Installation
```sh 
chmod +x install.sh
./install.sh
```

#### Monitoring
```sh 
systemctl --user status audio-patch.service
journalctl --user -u audio-patch.service -f
```