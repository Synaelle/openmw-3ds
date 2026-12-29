//! Text helpers for the game's files: their single-byte encodings, ASCII case, trimming.

/// The single-byte encoding of a Morrowind edition's files (OpenMW's `encoding` setting).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// Windows-1252: English and Western European editions.
    Win1252,
    /// Windows-1250: Central and Eastern European editions (Polish).
    Win1250,
}

impl Encoding {
    /// Its name in openmw.cfg.
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Win1252 => "win1252",
            Encoding::Win1250 => "win1250",
        }
    }

    /// Text in this encoding to UTF-8.
    pub fn to_utf8(self, text: &[u8]) -> String {
        match self {
            Encoding::Win1252 => cp1252_to_utf8(text),
            Encoding::Win1250 => cp1250_to_utf8(text),
        }
    }
}

/// Windows-1252's 0x80-0x9F block (the rest of the upper half is Latin-1, the same code points).
const HIGH_BLOCK: [u16; 32] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, //
    0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x008D, 0x017D, 0x008F, //
    0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, //
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178, //
];

/// Windows-1250's upper half, 0x80-0xFF (its five unused bytes kept as the same code points, like Windows-1252's).
const CP1250_UPPER: [u16; 128] = [
    0x20AC, 0x0081, 0x201A, 0x0083, 0x201E, 0x2026, 0x2020, 0x2021, //
    0x0088, 0x2030, 0x0160, 0x2039, 0x015A, 0x0164, 0x017D, 0x0179, //
    0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, //
    0x0098, 0x2122, 0x0161, 0x203A, 0x015B, 0x0165, 0x017E, 0x017A, //
    0x00A0, 0x02C7, 0x02D8, 0x0141, 0x00A4, 0x0104, 0x00A6, 0x00A7, //
    0x00A8, 0x00A9, 0x015E, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x017B, //
    0x00B0, 0x00B1, 0x02DB, 0x0142, 0x00B4, 0x00B5, 0x00B6, 0x00B7, //
    0x00B8, 0x0105, 0x015F, 0x00BB, 0x013D, 0x02DD, 0x013E, 0x017C, //
    0x0154, 0x00C1, 0x00C2, 0x0102, 0x00C4, 0x0139, 0x0106, 0x00C7, //
    0x010C, 0x00C9, 0x0118, 0x00CB, 0x011A, 0x00CD, 0x00CE, 0x010E, //
    0x0110, 0x0143, 0x0147, 0x00D3, 0x00D4, 0x0150, 0x00D6, 0x00D7, //
    0x0158, 0x016E, 0x00DA, 0x0170, 0x00DC, 0x00DD, 0x0162, 0x00DF, //
    0x0155, 0x00E1, 0x00E2, 0x0103, 0x00E4, 0x013A, 0x0107, 0x00E7, //
    0x010D, 0x00E9, 0x0119, 0x00EB, 0x011B, 0x00ED, 0x00EE, 0x010F, //
    0x0111, 0x0144, 0x0148, 0x00F3, 0x00F4, 0x0151, 0x00F6, 0x00F7, //
    0x0159, 0x016F, 0x00FA, 0x0171, 0x00FC, 0x00FD, 0x0163, 0x02D9, //
];

/// Windows-1252 (the encoding of English and Western Morrowind files) to UTF-8.
pub fn cp1252_to_utf8(text: &[u8]) -> String {
    text.iter()
        .map(|&byte| match byte {
            0x80..=0x9F => char::from_u32(u32::from(HIGH_BLOCK[usize::from(byte - 0x80)])).unwrap_or('?'),
            _ => char::from(byte),
        })
        .collect()
}

/// Windows-1250 (the encoding of Polish Morrowind files) to UTF-8.
pub fn cp1250_to_utf8(text: &[u8]) -> String {
    text.iter()
        .map(|&byte| match byte {
            0x80..=0xFF => char::from_u32(u32::from(CP1250_UPPER[usize::from(byte - 0x80)])).unwrap_or('?'),
            _ => char::from(byte),
        })
        .collect()
}

/// Lower case, ASCII only (game file names).
pub fn to_lower_ascii(text: &str) -> String {
    text.to_ascii_lowercase()
}

/// Without the spaces, tabs and line ends around it.
pub fn trim(text: &[u8]) -> &[u8] {
    let is_space = |c: &u8| matches!(c, b' ' | b'\t' | b'\r' | b'\n');
    let start = text.iter().position(|c| !is_space(c)).unwrap_or(text.len());
    let end = text.iter().rposition(|c| !is_space(c)).map_or(start, |i| i + 1);
    &text[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_cp1252() {
        assert_eq!(cp1252_to_utf8(b"caf\xE9 \x80"), "café €");
    }

    #[test]
    fn converts_cp1250() {
        // "Zażółć gęślą jaźń" and the capitals, as the Polish game writes them.
        assert_eq!(cp1250_to_utf8(b"Za\xBF\xF3\xB3\xE6 g\xEA\x9Cl\xB9 ja\x9F\xF1"), "Zażółć gęślą jaźń");
        assert_eq!(cp1250_to_utf8(b"\xA5\xC6\xCA\xA3\xD1\xD3\x8C\x8F\xAF \x80"), "ĄĆĘŁŃÓŚŹŻ €");
        assert_eq!(Encoding::Win1250.to_utf8(b"\xB3"), "ł");
        assert_eq!(Encoding::Win1252.to_utf8(b"\xB3"), "³");
    }

    #[test]
    fn trims() {
        assert_eq!(trim(b"  a b\r\n"), b"a b");
        assert_eq!(trim(b" \t "), b"");
    }
}
