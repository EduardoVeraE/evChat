---
title: Download
description: Get evChat for Linux, macOS, or Windows, with install instructions for each.
nav_order: 1
---

{% assign v = site.evchat_version %}
{% assign base = "https://github.com/EduardoVeraE/evChat/releases/download/v" | append: v %}

The current version is **v{{ v }}**. SHA-256 checksums are in
[checksums.txt]({{ base }}/checksums.txt). Older versions are on the
[releases page](https://github.com/EduardoVeraE/evChat/releases).

## Linux

Download a tarball with the binary, desktop file,
and icon:

- [evchat-v{{ v }}-x86_64-unknown-linux-gnu.tar.gz]({{ base }}/evchat-v{{ v }}-x86_64-unknown-linux-gnu.tar.gz)
- [evchat-v{{ v }}-aarch64-unknown-linux-gnu.tar.gz]({{ base }}/evchat-v{{ v }}-aarch64-unknown-linux-gnu.tar.gz)

evChat needs the standard egui libraries and ALSA:
`libglvnd`, `libxkbcommon`, `wayland`, `libx11`, and `alsa-lib` (on
Debian or Ubuntu: `libasound2`, `libgl1`, `libxkbcommon0`, `libwayland-client0`).
For color emoji, install `noto-fonts-emoji` (`fonts-noto-color-emoji` on
Debian). The file picker uses `xdg-desktop-portal`.

## macOS

One download for both Apple Silicon and Intel:

- [evchat-v{{ v }}-macos-universal.dmg]({{ base }}/evchat-v{{ v }}-macos-universal.dmg)

Open it and drag **evChat** to Applications.

### First open on macOS

This build is not notarized, so macOS blocks it the first time. Allow it in
Privacy & Security:

1. Double-click **evChat** in Applications. macOS says it cannot be
   opened because Apple cannot check it for malicious software. Click
   **Done**, not **Move to Trash**.
2. Open **System Settings**, then **Privacy & Security**.
3. Scroll down to the **Security** section, find *"evChat was blocked to
   protect your Mac"*, and click **Open Anyway**.
4. Authenticate, then click **Open Anyway** once more.

You can also clear the quarantine flag:

```sh
xattr -dr com.apple.quarantine /Applications/evChat.app
```

The `-r` also clears the flag from files inside the app bundle.

## Windows

The installer adds evChat to the Start menu and needs no administrator
rights. Choose x86_64 for most PCs or aarch64 for Windows on ARM:

- [evchat-v{{ v }}-x86_64-pc-windows-msvc-setup.exe]({{ base }}/evchat-v{{ v }}-x86_64-pc-windows-msvc-setup.exe)
- [evchat-v{{ v }}-aarch64-pc-windows-msvc-setup.exe]({{ base }}/evchat-v{{ v }}-aarch64-pc-windows-msvc-setup.exe)

To run evChat without installing it, download a zip, extract it, and run
`evchat.exe`.

- [evchat-v{{ v }}-x86_64-pc-windows-msvc.zip]({{ base }}/evchat-v{{ v }}-x86_64-pc-windows-msvc.zip)
- [evchat-v{{ v }}-aarch64-pc-windows-msvc.zip]({{ base }}/evchat-v{{ v }}-aarch64-pc-windows-msvc.zip)

SmartScreen may warn about an unknown publisher on first run. Choose **More
info**, then **Run anyway**.
