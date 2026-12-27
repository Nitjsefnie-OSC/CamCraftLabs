#!/bin/sh
# Runs LinuxCNC `rs274` on each program of list.txt in the current directory and writes <program>.canon
# (our own runner; lane/nc-sim-rs274.sh puts it into the container; CamCraftLabs#663).
#
# At the end of a program with no end rs274 repeats its message for ever, and it goes on when nobody
# reads its output. So the filter reads from a named pipe, and rs274 is stopped as soon as it is done.
set -u
while IFS= read -r f; do
  rm -f rs274.pipe
  mkfifo rs274.pipe || exit 1
  timeout -k 5 300 rs274 -t tools.tbl -n 0 -g "$f" > rs274.pipe 2>&1 </dev/null &
  run=$!
  awk -f rs274-end.awk < rs274.pipe > "$f.canon"
  kill "$run" 2>/dev/null
  wait "$run" 2>/dev/null
done < list.txt
rm -f rs274.pipe
