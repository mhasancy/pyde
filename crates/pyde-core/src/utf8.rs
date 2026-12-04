//! Incremental UTF-8 decoding for process output.
//!
//! Pipes deliver arbitrary byte chunks, so a multi-byte character can be split
//! across two reads. The decoder keeps an incomplete tail until the next chunk
//! arrives instead of printing replacement characters.

/// A decoder that turns a byte stream into text, one chunk at a time.
#[derive(Default)]
pub struct Utf8Decoder {
    pending: Vec<u8>,
}

impl Utf8Decoder {
    /// Decode as much of `pending + bytes` as possible.
    ///
    /// Invalid sequences become U+FFFD. An incomplete character at the end of
    /// the chunk is kept for the next call.
    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut out = String::new();
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(text) => {
                    out.push_str(text);
                    self.pending.clear();
                    return out;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    out.push_str(&String::from_utf8_lossy(&self.pending[..valid]));
                    match error.error_len() {
                        Some(bad) => {
                            out.push(char::REPLACEMENT_CHARACTER);
                            self.pending.drain(..valid + bad);
                        }
                        None => {
                            // An incomplete character at the end: keep it.
                            self.pending.drain(..valid);
                            return out;
                        }
                    }
                }
            }
        }
    }

    /// Flush whatever is left when the stream ends.
    pub fn finish(&mut self) -> String {
        let rest = String::from_utf8_lossy(&self.pending).into_owned();
        self.pending.clear();
        rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_ascii_through() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.push(b"hello\n"), "hello\n");
        assert_eq!(decoder.finish(), "");
    }

    #[test]
    fn joins_a_character_split_across_chunks() {
        let mut decoder = Utf8Decoder::default();
        let text = "caf\u{e9} \u{1f600}";
        let bytes = text.as_bytes();
        let mut out = String::new();
        for byte in bytes {
            out.push_str(&decoder.push(&[*byte]));
        }
        out.push_str(&decoder.finish());
        assert_eq!(out, text);
    }

    #[test]
    fn replaces_invalid_bytes() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.push(b"a\xffb"), "a\u{FFFD}b");
    }

    #[test]
    fn finish_flushes_a_truncated_tail() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.push(&[0xE0, 0xA6]), "");
        assert_eq!(decoder.finish(), "\u{FFFD}");
    }
}
