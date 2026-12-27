#!/bin/sh
# Stops unless the SolidCraft command line is the pinned version (pin.env beside this script): the
# test designs, and what we promise in `min_host_version`, are made and tested with that one only.
# Our own script (CamCraftLabs#1338).
#
# Usage: require.sh [command]   (default: solidcraft-cli on PATH)
set -eu

. "$(cd "$(dirname "$0")" && pwd)/pin.env"
cli=${1:-solidcraft-cli}
if ! command -v "$cli" >/dev/null 2>&1; then
  echo "$cli is not on PATH: install SolidCraft $SOLIDCRAFT_VERSION with tools/solidcraft-cli/install.sh <folder>" >&2
  exit 1
fi
found=$("$cli" --version)
for word in $found; do
  [ "${word#v}" != "$SOLIDCRAFT_VERSION" ] || exit 0
done
echo "SolidCraft $SOLIDCRAFT_VERSION is needed (tools/solidcraft-cli/install.sh <folder>), found: $found" >&2
exit 1
