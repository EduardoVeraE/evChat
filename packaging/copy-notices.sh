#!/usr/bin/env bash
# Copy the project and bundled asset notices to an existing staging directory.
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cp "$repo/LICENSE" "$repo/THIRD-PARTY-NOTICES.md" \
   "$repo/assets/fonts/Inter-LICENSE.txt" "$repo/assets/fonts/NotoColorEmoji-LICENSE.txt" \
   "$repo/assets/icons/LICENSE.txt" "$1/"
mv "$1/LICENSE.txt" "$1/Icons-LICENSE.txt"
