use encoding_rs::{UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1252, WINDOWS_1254};

/// Supported character encodings for read-only text decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextDecoder {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Windows1254,
    Iso8859_9,
    Windows1252,
    Ascii,
}

impl TextDecoder {
    /// All available decoders in display order.
    pub const ALL: &'static [Self] = &[
        Self::Utf8,
        Self::Utf8Bom,
        Self::Utf16Le,
        Self::Utf16Be,
        Self::Windows1254,
        Self::Iso8859_9,
        Self::Windows1252,
        Self::Ascii,
    ];

    /// Human-readable label shown in the UI dropdown.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 (BOM)",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Windows1254 => "Windows-1254",
            Self::Iso8859_9 => "ISO-8859-9",
            Self::Windows1252 => "Windows-1252",
            Self::Ascii => "ASCII",
        }
    }

    /// Decodes raw bytes using lossy decoding so invalid byte sequences never panic.
    ///
    /// Returns the decoded text and a boolean indicating whether any invalid
    /// sequences had to be replaced with `U+FFFD`.
    pub fn decode(self, bytes: &[u8]) -> (String, bool) {
        match self {
            Self::Utf8 => {
                let (cow, had_errors) = UTF_8.decode_without_bom_handling(bytes);
                (cow.into_owned(), had_errors)
            }
            Self::Utf8Bom => {
                let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
                let (cow, had_errors) = UTF_8.decode_without_bom_handling(stripped);
                (cow.into_owned(), had_errors)
            }
            Self::Utf16Le => {
                let stripped = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
                let (cow, had_errors) = UTF_16LE.decode_without_bom_handling(stripped);
                (cow.into_owned(), had_errors)
            }
            Self::Utf16Be => {
                let stripped = bytes.strip_prefix(&[0xFE, 0xFF]).unwrap_or(bytes);
                let (cow, had_errors) = UTF_16BE.decode_without_bom_handling(stripped);
                (cow.into_owned(), had_errors)
            }
            Self::Windows1254 | Self::Iso8859_9 => {
                let (cow, had_errors) = WINDOWS_1254.decode_without_bom_handling(bytes);
                (cow.into_owned(), had_errors)
            }
            Self::Windows1252 => {
                let (cow, had_errors) = WINDOWS_1252.decode_without_bom_handling(bytes);
                (cow.into_owned(), had_errors)
            }
            Self::Ascii => decode_ascii_lossy(bytes),
        }
    }
}

/// Decodes strict 7-bit ASCII, replacing any byte >= 0x80 with U+FFFD.
fn decode_ascii_lossy(bytes: &[u8]) -> (String, bool) {
    let mut out = String::with_capacity(bytes.len());
    let mut had_errors = false;

    for &b in bytes {
        if b.is_ascii() {
            out.push(b as char);
        } else {
            out.push('\u{FFFD}');
            had_errors = true;
        }
    }

    (out, had_errors)
}

#[cfg(test)]
mod tests {
    use super::TextDecoder;

    #[test]
    fn decodes_utf8_and_strips_bom_when_selected() {
        let bom_bytes = b"\xEF\xBB\xBFMerhaba";
        let (plain, err1) = TextDecoder::Utf8Bom.decode(bom_bytes);
        assert_eq!(plain, "Merhaba");
        assert!(!err1);

        let (with_bom, err2) = TextDecoder::Utf8.decode(bom_bytes);
        assert_eq!(with_bom, "\u{FEFF}Merhaba");
        assert!(!err2);
    }

    #[test]
    fn decodes_turkish_windows_1254_and_iso_8859_9() {
        // "şğüöçıİ" in Windows-1254 / ISO-8859-9
        let bytes = [0xFE, 0xF0, 0xFC, 0xF6, 0xE7, 0xFD, 0xDD];
        let (w1254, err1) = TextDecoder::Windows1254.decode(&bytes);
        let (iso, err2) = TextDecoder::Iso8859_9.decode(&bytes);
        assert_eq!(w1254, "şğüöçıİ");
        assert_eq!(iso, "şğüöçıİ");
        assert!(!err1);
        assert!(!err2);
    }

    #[test]
    fn handles_invalid_bytes_without_panicking() {
        let invalid_utf8 = [0xFF, 0xFE, b'a', 0x80, b'b'];
        let (decoded, had_errors) = TextDecoder::Utf8.decode(&invalid_utf8);
        assert!(had_errors);
        assert!(decoded.contains('\u{FFFD}'));
        assert!(decoded.contains('a'));
        assert!(decoded.contains('b'));

        let (ascii, ascii_err) = TextDecoder::Ascii.decode(b"ok\xFF!");
        assert!(ascii_err);
        assert_eq!(ascii, "ok\u{FFFD}!");
    }

    #[test]
    fn decodes_utf16_le_and_be_with_bom() {
        let le = [0xFF, 0xFE, b'A', 0x00, b'B', 0x00];
        let (out_le, err_le) = TextDecoder::Utf16Le.decode(&le);
        assert_eq!(out_le, "AB");
        assert!(!err_le);

        let be = [0xFE, 0xFF, 0x00, b'A', 0x00, b'B'];
        let (out_be, err_be) = TextDecoder::Utf16Be.decode(&be);
        assert_eq!(out_be, "AB");
        assert!(!err_be);
    }
}
