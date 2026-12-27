#!/bin/sh
# Runs LinuxCNC `rs274` on each program of list.txt in the current directory and writes <program>.canon
# (our own runner; lane/nc-sim-rs274.sh puts it into the container; CamCraftLabs#663).
#
# At the end of a program with no end rs274 repeats its message for ever, and it goes on when nobody
# reads its output. So the filter reads from a named pipe, and rs274 is stopped as soon as it is done.
# A program that reaches the time limit (RS274_LIMIT seconds) fails the run: its output is not complete.
set -u
failed=0
while IFS= read -r f; do
  rm -f rs274.pipe
  mkfifo rs274.pipe || exit 1
  timeout -k 5 "${RS274_LIMIT:-300}" rs274 -t tools.tbl -n 0 -g "$f" > rs274.pipe 2>&1 </dev/null &
  run=$!
  filter=0
  awk -f rs274-end.awk < rs274.pipe > "$f.canon" || filter=$?
  if [ "$filter" = 3 ]; then
    kill "$run" 2>/dev/null
    wait "$run" 2>/dev/null
    continue
  fi
  wait "$run" 2>/dev/null
  case $? in
    124 | 137)
      echo "rs274: $f reached the time limit; its output is not complete" >&2
      failed=1
      ;;
  esac
done < list.txt
rm -f rs274.pipe
exit "$failed"
