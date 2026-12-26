---
issue: 1435
summary: "the translated finding texts are packed with deflate when a crate is compiled and unpacked at the first text of a language (new direct dependency miniz_oxide, already in the lock file); the plugins' own labels stay plain because describe and the listener run on a fixed fuel; CI is red below 0.5 MiB of room"
---

## CamCraftLabs#1435 - The texts of the findings are packed in the plugins' modules

**What filled the module.** SolidCraft takes a command's component of at most 16 MiB. The core module of Moldability had 14.83 MiB (Rust 1.101.0, 2026-12-26), 7.75 MiB of it data:

| Data | Before | After |
| --- | ---: | ---: |
| Texts of the mold crate, 10 languages | 4.42 MiB | 0.57 MiB |
| Texts of the machinability crate, 10 languages | 1.77 MiB | 0.45 MiB |
| The two plugins' own labels, all languages | 0.68 MiB | 0.67 MiB |
| Rules, sources, tables and pictures | 0.49 MiB | 0.49 MiB |
| English texts, ids and the rest | 0.40 MiB | 0.59 MiB |
| **All data** | **7.75 MiB** | **2.76 MiB** |

The texts of the mold crate were in the module twice: their tables were constants, and a constant is compiled in again in each part of the program that uses it. The module now has 9.87 MiB.

**Decided.** The build scripts of `mold` and `machinability` pack the texts of each language into one deflate stream (RFC 1951). `findings::packed` unpacks a language when its first text is read, and keeps the table until the program ends. The ids are in the module once for all languages. English is not packed.

**The dependency.** `miniz_oxide` 0.9 (MIT OR Zlib OR Apache-2.0, Rust only), used by `findings` to unpack and by the two build scripts to pack. It was in the lock file already: `flate2`, which `camproj-cache` uses, is built on it.

**The plugins' own labels stay plain.** A panel's `describe` and the `design.changed` listener read them on a small fixed fuel (CamCraftLabs#384, CamCraftLabs#566), and unpacking a language there could use it up. Today both read English only, because SolidCraft gives a plugin no language. When it does, the listener must still read no finding text.

**A stream that cannot be unpacked** gives no texts, and the reader sees English. The tests compare every packed text with its file, so a damaged stream does not get through CI.

**The limit in CI.** `crates/moldability-plugin/ci/module_room.py` prints the room below 16 MiB at each run and fails below 0.5 MiB.

**Dropped.**
- *Only removing the second copy*: about 3.4 MiB of room, under the 4 MiB that the issue asks for, and each new language would take about 0.45 MiB of it. Packed, it takes about 0.17 MiB, with the labels.
- *A packing of our own, without a dependency*: more code to keep right, for a format that a crate in the lock file already has.
- *Small blocks, so that one text costs little to read*: a language unpacks in 1 to 2 ms in WebAssembly, so there is nothing to win yet.

**Cost to change.** Small: `Texts::Plain` takes the tables as they were, and a build script chooses with one line (`tables.rs` or `packed.rs` in `build-support/`).
