#!/bin/sh
# Installs the pinned programs of the plugins' tests and releases into <folder>, for Linux and macOS,
# each checked against its SHA-256 before it is unpacked:
#   solidcraft-cli  SolidCraft's command line, the version and the sums of pin.env beside this script
#   wasm-tools      Bytecode Alliance: wraps a plugin's core module as a WebAssembly component
# Without a program name it installs both. Prints the path of each program and, in GitHub Actions,
# adds its folder to PATH. Original script (CamCraftLabs#222, #1338).
#
# Usage: install.sh <folder> [solidcraft-cli] [wasm-tools]
set -eu

here=$(cd "$(dirname "$0")" && pwd)
. "$here/pin.env"
# The digests that `gh release view v<version> -R bytecodealliance/wasm-tools --json assets` lists.
WASM_TOOLS_VERSION=1.243.0
WASM_TOOLS_SHA256_LINUX_X86_64=f261622f8015d38ebe9c3345cc2f7bb5de055d3a66ab44efdf78f11068ed9d9f

dest=${1:?usage: install.sh <folder> [solidcraft-cli] [wasm-tools]}
shift
[ $# -gt 0 ] || set -- solidcraft-cli wasm-tools
mkdir -p "$dest"

system=$(uname -s)-$(uname -m)

# fetch <program> <url> <sha256>
fetch() {
  asset=$(basename "$2")
  mkdir -p "$dest/$1"
  curl -fsSL --retry 3 -o "$dest/$1/$asset" "$2"
  echo "$3  $dest/$1/$asset" | sha256sum -c - >&2
  case "$asset" in
    *.zip) unzip -q "$dest/$1/$asset" -d "$dest/$1" ;;
    *) tar -xzf "$dest/$1/$asset" -C "$dest/$1" ;;
  esac
  rm "$dest/$1/$asset"
  bin=$(find "$dest/$1" -type f -name "$1" | head -n 1)
  if [ -z "$bin" ]; then
    echo "no $1 in $asset" >&2
    exit 1
  fi
  chmod +x "$bin"
  if [ -n "${GITHUB_PATH:-}" ]; then
    dirname "$bin" >> "$GITHUB_PATH"
  fi
  echo "$bin"
}

for program in "$@"; do
  case "$program $system" in
    "solidcraft-cli Linux-x86_64") asset=linux-x86_64.tar.gz sum=$SOLIDCRAFT_SHA256_LINUX_X86_64 ;;
    "solidcraft-cli Linux-aarch64") asset=linux-aarch64.tar.gz sum=$SOLIDCRAFT_SHA256_LINUX_AARCH64 ;;
    "solidcraft-cli Darwin-x86_64") asset=macos-x86_64.zip sum=$SOLIDCRAFT_SHA256_MACOS_X86_64 ;;
    "solidcraft-cli Darwin-arm64") asset=macos-aarch64.zip sum=$SOLIDCRAFT_SHA256_MACOS_AARCH64 ;;
    "wasm-tools Linux-x86_64") asset=x86_64-linux.tar.gz sum=$WASM_TOOLS_SHA256_LINUX_X86_64 ;;
    *) echo "install.sh: no pinned $program for $system" >&2; exit 1 ;;
  esac
  case "$program" in
    solidcraft-cli)
      fetch solidcraft-cli "https://github.com/tangency-labs/solidcraft/releases/download/v$SOLIDCRAFT_VERSION/solidcraft-cli-$SOLIDCRAFT_VERSION-$asset" "$sum" ;;
    wasm-tools)
      fetch wasm-tools "https://github.com/bytecodealliance/wasm-tools/releases/download/v$WASM_TOOLS_VERSION/wasm-tools-$WASM_TOOLS_VERSION-$asset" "$sum" ;;
  esac
done
