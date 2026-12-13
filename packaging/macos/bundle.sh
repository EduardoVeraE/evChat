#!/bin/bash
# Build a local evChat app bundle from a GUI binary on macOS.
#
#   packaging/macos/bundle.sh <binary> <staging-dir>/evchat-desktop.app <version>
#
# Generate the .icns from the committed 1024px PNG with macOS iconutil.
# Info.plist is next to this script.
set -euo pipefail

binary="$1"
app="$2"
version="$3"
numeric_version="${version%%-*}"
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
source "$repo/product.env"

if [[ "$(basename "$app")" != "$EVCHAT_SLUG.app" || ! -x "$binary" ||
      ! "$numeric_version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Expected an executable, a staging path ending in $EVCHAT_SLUG.app, and a version." >&2
    exit 1
fi
# Never replace an existing app, even when the caller points to its path.
mkdir "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

render() {
    sed -e "s|__VERSION__|$numeric_version|g" \
        -e "s|__PRODUCT_NAME__|$EVCHAT_NAME|g" \
        -e "s|__APP_ID__|$EVCHAT_APP_ID|g" \
        -e "s|__SLUG__|$EVCHAT_SLUG|g" "$1"
}

cp "$binary" "$app/Contents/MacOS/$EVCHAT_SLUG"
chmod 755 "$app/Contents/MacOS/$EVCHAT_SLUG"
render "$here/Info.plist" > "$app/Contents/Info.plist"

# Starting in the tray at login: a login item cannot pass --start-hidden, so
# SMAppService registers this agent from the bundle instead.
mkdir -p "$app/Contents/Library/LaunchAgents"
render "$here/autostart.plist" > "$app/Contents/Library/LaunchAgents/$EVCHAT_APP_ID.autostart.plist"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
iconset="$scratch/$EVCHAT_SLUG.iconset"
mkdir -p "$iconset"
# iconutil reads these base sizes and optional @2x versions. It ignores 64x64.
for size in 16 32 128 256 512; do
    sips -z $size $size "$here/icon-1024.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z $double $double "$here/icon-1024.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/$EVCHAT_SLUG.icns"

# The notification plays ZapFast's built-in sounds from the bundle by name, so
# Do Not Disturb and Focus silence them (src/notify/macos.rs).
sounds="$here/../../assets/sounds"
cp "$sounds/receive.wav" "$app/Contents/Resources/zapfast-receive.wav"
cp "$sounds/alert.wav" "$app/Contents/Resources/zapfast-alert.wav"

mkdir "$app/Contents/Resources/notices"
bash "$repo/packaging/copy-notices.sh" "$app/Contents/Resources/notices"

# Local builds only: no developer identity, signing secrets or notarization.
codesign --force --entitlements "$here/entitlements.plist" --sign - "$app"
codesign --verify --strict "$app"

echo "$app"
