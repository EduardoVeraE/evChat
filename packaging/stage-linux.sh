#!/usr/bin/env bash
# Assemble a staged Linux payload rooted at /usr; do not install it or set a
# default URI handler. Run with a native Linux build and a new output path.
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source "$repo/product.env"
binary="$1"
destination="$2"
[[ -x "$binary" ]] || { echo "Not an executable: $binary" >&2; exit 1; }
mkdir "$destination"
prefix="$destination/usr"
share="$prefix/share"
icons="$share/icons/hicolor/scalable/apps"
docs="$share/doc/$EVCHAT_SLUG"
mkdir -p "$prefix/bin" "$share/applications" "$icons" "$docs"
install -m755 "$binary" "$prefix/bin/$EVCHAT_SLUG"
install -m644 "$repo/packaging/icons/zapfast.svg" "$icons/$EVCHAT_APP_ID.svg"
sed -e "s|__PRODUCT_NAME__|$EVCHAT_NAME|g" \
    -e "s|__APP_ID__|$EVCHAT_APP_ID|g" \
    -e "s|__SLUG__|$EVCHAT_SLUG|g" \
    "$repo/packaging/applications/evchat.desktop.in" > "$share/applications/$EVCHAT_APP_ID.desktop"
bash "$repo/packaging/copy-notices.sh" "$docs"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$share/applications/$EVCHAT_APP_ID.desktop"
fi
