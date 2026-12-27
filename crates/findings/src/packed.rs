//! The texts of one language, packed when the crate is compiled and unpacked when its first text is
//! read (CamCraftLabs#1435). `build-support/packed.rs` makes the streams.
//! Provenance: our own code; the format is deflate (RFC 1951), which miniz_oxide reads.

use crate::catalog::Entries;

/// The table of a stream that holds a text for each of `ids`, in their order, with a zero byte
/// between them: `size` bytes when unpacked. An empty text is one that the language does not have.
///
/// The table stays until the program ends, so the caller keeps it and calls this once for a
/// language. A stream that is damaged gives no texts, and the reader sees English; the tests of a
/// crate with packed texts compare each of them with its file.
pub fn unpack(ids: &'static [&'static str], size: usize, packed: &[u8]) -> Entries {
    let Some(all) = miniz_oxide::inflate::decompress_to_vec_with_limit(packed, size)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|all| all.len() == size)
    else {
        return &[];
    };
    let all: &'static str = Box::leak(all.into_boxed_str());
    let texts: Vec<(&str, &str)> = ids
        .iter()
        .copied()
        .zip(all.split('\0'))
        .filter(|(_, text)| !text.is_empty())
        .collect();
    Box::leak(texts.into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use super::unpack;

    /// `ab`, a zero byte, nothing, a zero byte and `c`, as one stored block (RFC 1951, 3.2.4).
    const STORED: &[u8] = &[1, 5, 0, 250, 255, b'a', b'b', 0, 0, b'c'];

    #[test]
    fn a_stream_gives_the_texts_that_the_language_has() {
        let texts = unpack(&["x", "y", "z"], 5, STORED);
        assert_eq!(texts, [("x", "ab"), ("z", "c")]);
    }

    #[test]
    fn a_damaged_stream_gives_no_text() {
        for (size, packed) in [(5, &STORED[..8]), (4, STORED), (6, STORED), (5, &[7][..])] {
            assert!(unpack(&["x", "y", "z"], size, packed).is_empty(), "{size}");
        }
    }
}
