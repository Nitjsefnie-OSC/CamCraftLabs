#!/bin/sh
# Installs the two programs the plugin's CI needs into <folder>: tools/solidcraft-cli has the versions,
# the sums and the work (CamCraftLabs#220, #1338). Original script.
set -eu

exec sh "$(dirname "$0")/../../../tools/solidcraft-cli/install.sh" "$@"
