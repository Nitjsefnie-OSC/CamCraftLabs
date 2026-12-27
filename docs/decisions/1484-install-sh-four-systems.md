---
issue: 1484
summary: "install.sh pins wasm-tools for all four pinned systems, checks the SHA-256 with shasum -a 256 when sha256sum is missing, and says in its head that the default works on the four systems of pin.env"
---

## CamCraftLabs#1484 - the default install finishes on every pinned system

**Decided.**

- `tools/solidcraft-cli/install.sh` now pins wasm-tools 1.243.0 for all four systems the pin covers
  (Linux and macOS, x86_64 and arm64), as it already did for solidcraft-cli. The three new digests are
  the ones `gh release view v1.243.0 -R bytecodealliance/wasm-tools --json assets` lists. The default
  command (`install.sh <folder>` with no program named) therefore finishes on all four systems, and
  the script's head says so.
- The checksum step checks with `sha256sum` when the system has it, and with `shasum -a 256 -c` when
  it does not: a stock Mac has `shasum` and no `sha256sum`, and stopped at the first download.
- Tests (`scripts/workflows/test_solidcraft_cli.py`, which CI runs): the default install on each of
  the four systems asks for the right asset of each program and leaves both programs executable; a
  system with no `sha256sum` refuses a download whose sum does not match, checked by `shasum`; and
  every pinned digest in `pin.env` and the script is 64 hex digits. The stand-ins run on an isolated
  PATH, so the machine's own checksum tool cannot decide the outcome.

**Why.** The issue reproduces `install.sh <folder>` on an arm64 Mac: SolidCraft installs, then the
script stops with `no pinned wasm-tools for Darwin-arm64`. SolidCraft is pinned for four systems;
wasm-tools for one, so the default was broken on three of them. The checksum point came from reading
the script: every Mac without `sha256sum` stopped at the first download. This PR is stacked on
CamCraftLabs#1478's branch, because the script exists only there and the other install scripts hand
over to it.

**Dropped.**

- Saying in the head which systems the default works on, without pinning the other three (the
  issue's other option): dropped, because it leaves the plugin installs broken on a Mac for no
  saving — three data lines fix it, and the digests come from the same release page the script
  already names.
- Moving the wasm-tools version and digests into `pin.env`: `pin.env` is the SolidCraft pin, read by
  `newest.py`, the workflows and `require.sh`; nothing else reads the wasm-tools pin, so it stays
  beside its only user.
- Windows: solidcraft-cli is not pinned for it either, so the default says it works on the four
  systems of `pin.env` and nowhere else.

**Cost to change.** Adding a system means one asset name and one digest in `install.sh`'s case (and
one line in `pin.env` for SolidCraft), plus the system in the test's `SYSTEMS` list. Dropping a
system means deleting its lines; no script or test outside this folder reads the pins.
