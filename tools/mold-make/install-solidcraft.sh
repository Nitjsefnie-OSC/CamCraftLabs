#!/bin/sh
# Installs SolidCraft's command line into the given folder for the mold make lane (CamCraftLabs#234):
# tools/solidcraft-cli has the version, the sums and the work (CamCraftLabs#1338). Our own script.
set -eu

exec sh "$(dirname "$0")/../solidcraft-cli/install.sh" "${1:?usage: install-solidcraft.sh <folder>}" solidcraft-cli
