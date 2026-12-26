//! Java ISO-2022-JP and ISO-2022-KR modes, with Windows overrides relative to the two
//! JIS views. Decoder controls and encoder designations commit separately
//! from the next graphic character, including at buffer boundaries.
use super::double_byte::{self, Decoded, JIS0208, JIS0212};
use std::sync::OnceLock;
include!("../../data/japanese.rs");

pub const JP: i32 = 228;
pub const JP2: i32 = 229;
pub const WIN: i32 = 230;
pub const WIN8: i32 = 231;
pub const MS20: i32 = 232;
pub const MS21: i32 = 233;
pub const KR: i32 = 234;
#[path = "jis_auto.rs"]
pub mod auto;
#[path = "iso2022_cn.rs"]
mod chinese;
pub use auto::AUTO;
pub const CN: i32 = 235;
pub const CN_GB: i32 = 236;
pub const CN_CNS: i32 = 237;
pub const LAST: i32 = CN_CNS;
pub fn replacement(k: i32) -> &'static [u8] {
    if k >= KR { b"?" } else { REPLACEMENT }
}
pub const REPLACEMENT: &[u8] = b"!)";
pub const RESET: &[u8] = b"\x1b(B";
const ASCII: u8 = 0;
const ROMAN: u8 = 1;
const KANA: u8 = 2;
const MAIN: u8 = 3;
const EXTRA: u8 = 4;
const NONE: u16 = 0xffff;

pub fn historical(k: i32) -> Option<&'static str> {
    Some(match k {
        AUTO => "JISAutoDetect",
        JP => "ISO2022JP",
        JP2 => "ISO2022JP2",
        WIN | WIN8 => "windows-iso2022jp",
        MS20 => "MS50220",
        MS21 => "MS50221",
        KR => "ISO2022KR",
        CN => "ISO2022CN",
        CN_GB => "ISO2022CN_GB",
        CN_CNS => "ISO2022CN_CNS",
        _ => return None,
    })
}
pub fn extended(k: i32) -> bool {
    matches!(k, JP2 | MS20 | MS21)
}

fn patch(runs: &[[u16; 3]], key: u16) -> Option<u16> {
    let &[lo, _, base] = runs.get(runs.partition_point(|v| v[1] < key))?;
    if key < lo {
        return None;
    }
    Some(base + (key - lo))
}

fn plane(extra: bool, encoder: bool) -> double_byte::View<'static> {
    static PLANES: [OnceLock<double_byte::View<'static>>; 4] = [const { OnceLock::new() }; 4];
    *PLANES[extra as usize * 2 + encoder as usize].get_or_init(|| {
        let codec = double_byte::codec(if extra { JIS0212 } else { JIS0208 }).unwrap();
        if encoder {
            codec.encoder()
        } else {
            codec.decoder()
        }
    })
}

fn graphic(k: i32, extra: bool, bytes: &[u8]) -> u16 {
    let [a, b] = [bytes[0], bytes[1]];
    if !(33..=126).contains(&a) || !(33..=126).contains(&b) || (extra && !extended(k)) {
        return NONE;
    }
    if k >= WIN {
        let i = u16::from(a - 33) * 94 + u16::from(b - 33) + if extra { 8836 } else { 0 };
        let value = match k {
            WIN8 => patch(WIN8_DEC, i).or_else(|| patch(WIN_DEC, i)),
            WIN => patch(WIN_DEC, i),
            _ => patch(MS_DEC, i),
        };
        if let Some(u) = value {
            return u;
        }
    }
    match plane(extra, false).next(bytes) {
        Decoded::Unit(u, _) => u,
        _ => NONE,
    }
}

fn code(k: i32, u: u16) -> u16 {
    match u {
        0..=127 => return u,
        0xa5 => return 0x25c,
        0x203e => return 0x27e,
        0xff61..=0xff9f => {
            return if k == MS20 {
                FULL_KANA[(u - 0xff61) as usize]
            } else {
                u - 0xff61 + 0x121
            };
        }
        _ => {}
    }
    if k >= WIN {
        let value = match k {
            WIN8 => patch(WIN8_ENC, u).or_else(|| patch(WIN_ENC, u)),
            WIN => patch(WIN_ENC, u),
            _ => patch(MS_ENC, u),
        };
        if let Some(v) = value {
            return v;
        }
    }
    let Some(ch) = char::from_u32(u.into()) else {
        return NONE;
    };
    if let Some(v) = plane(false, true).encode(ch) {
        return v;
    }
    if extended(k)
        && let Some(v) = plane(true, true).encode(ch)
    {
        return v | 0x8000;
    }
    NONE
}

pub fn verify() {
    for k in JP..=MS21 {
        let mut hash = 0u64;
        let mut add = |v| hash = hash.wrapping_mul(16777619).wrapping_add(u64::from(v));
        for extra in [false, true] {
            for a in 33..=126 {
                for b in 33..=126 {
                    add(graphic(k, extra, &[a, b]));
                }
            }
        }
        for u in 0..=u16::MAX {
            add(code(k, u));
        }
        assert_eq!(hash, HASHES[(k - JP) as usize], "ISO-2022-JP variant {k}");
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Decoder(pub u8);
pub enum Item {
    Shift(Decoder, usize),
    Unit(u16, usize),
    Malformed(usize),
    Unmappable(usize),
    Incomplete,
}
fn korean(encode: bool) -> double_byte::View<'static> {
    static TABLES: [OnceLock<double_byte::View<'static>>; 2] = [const { OnceLock::new() }; 2];
    *TABLES[encode as usize].get_or_init(|| {
        let codec = double_byte::CODECS
            .iter()
            .find(|c| c.name == "EUC-KR")
            .unwrap();
        if encode {
            codec.encoder()
        } else {
            codec.decoder()
        }
    })
}

impl Decoder {
    fn korean(self, input: &[u8]) -> Item {
        use Item::*;
        match input {
            [] => Incomplete,
            [14, ..] => Shift(Self(1), 1),
            [15, ..] => Shift(Self(0), 1),
            [27, ..] if input.len() < 4 => Incomplete,
            [27, b'$', b')', b'C', ..] => Shift(self, 4),
            [27, b'N' | b'O', _, _, ..] => Unit(0xfffd, 4),
            [27, ..] => Malformed(2),
            [b, ..] if self.0 == 0 => Unit((*b).into(), 1),
            [a, b, ..] => {
                let u = korean(false).get(u16::from_be_bytes([a | 128, b | 128]));
                Unit(if u == NONE { 0xfffd } else { u }, 2)
            }
            _ => Incomplete,
        }
    }
    pub fn next(self, k: i32, input: &[u8]) -> Item {
        use Item::*;
        if k == AUTO {
            return auto::next(self, input);
        }
        if k >= CN {
            return chinese::next(self, input);
        }
        if k == KR {
            return self.korean(input);
        }
        let Some(&b) = input.first() else {
            return Incomplete;
        };
        let mode = self.0 & 7;
        match b {
            128.. => return Malformed(1),
            14 => return Shift(Self(mode << 3 | KANA), 1),
            15 => return Shift(Self((self.0 & 0x38) | ((self.0 >> 3) & 7)), 1),
            27 => {
                let [_, second, third, ..] = *input else {
                    return Incomplete;
                };
                let (mode, len) = match (second, third) {
                    (b'(', b'B') => (ASCII, 3),
                    (b'(', b'J') => (ROMAN, 3),
                    (b'(', b'I') => (KANA, 3),
                    (b'$', b'B' | b'@') => (MAIN, 3),
                    (b'$', b'(') if extended(k) => match input.get(3) {
                        None => return Incomplete,
                        Some(b'D') => (EXTRA, 4),
                        _ => return Malformed(4),
                    },
                    (b'(' | b'$', _) => return Malformed(3),
                    _ => return Malformed(2),
                };
                return Shift(Self((self.0 & 0x38) | mode), len);
            }
            _ => {}
        }
        match mode {
            ROMAN => Unit(
                match b {
                    92 => 0xa5,
                    126 => 0x203e,
                    _ => b.into(),
                },
                1,
            ),
            KANA if b > 0x5f => Malformed(1),
            KANA => Unit(0xff40 + u16::from(b), 1),
            MAIN | EXTRA if input.len() < 2 => Incomplete,
            MAIN | EXTRA => match graphic(k, mode == EXTRA, input) {
                NONE => Unmappable(2),
                v => Unit(v, 2),
            },
            _ => Unit(b.into(), 1),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Encoder(pub u8);
pub fn mapped(k: i32, ch: char) -> Option<u16> {
    if k == CN || k == AUTO {
        return None;
    }
    if k >= CN_GB {
        return chinese::mapped(k, ch);
    }
    if k == KR {
        return korean(true).encode(ch);
    }
    let v = code(k, u16::try_from(ch as u32).ok()?);
    (v != NONE).then_some(v)
}
impl Encoder {
    // A None code selects replacement mode for malformed or unmappable input.
    pub fn write(
        &mut self,
        k: i32,
        code: Option<u16>,
        replacement: &[u8],
        mut emit: impl FnMut(&[u8]) -> bool,
    ) -> bool {
        if k >= KR {
            // Korean and Chinese designations are scoped to the current line. The entire
            // shift and character must fit before advancing either buffer.
            let Some(code) = code else {
                // Replacements start in ASCII, even after a shifted pair.
                if self.0 & 1 != 0 {
                    if !emit(&[15]) {
                        return false;
                    }
                    self.0 &= !1;
                }
                return emit(replacement);
            };
            let mut out = [0; 8];
            let mut n = 0;
            let mut state = self.0;
            if code < 128 {
                if state & 1 != 0 {
                    out[0] = 15;
                    n = 1;
                    state &= !1;
                }
                out[n] = code as u8;
                n += 1;
                if code == 10 {
                    state = 0;
                }
            } else if k == CN_CNS && code & 0x8080 != 0x8080 {
                let (flag, designation, shift) = if code & 0x8000 == 0 {
                    (4, b"\x1b$*H", b'N')
                } else {
                    (8, b"\x1b$+I", b'O')
                };
                if state & flag == 0 {
                    out[..4].copy_from_slice(designation);
                    state |= flag;
                    n = 4;
                }
                out[n..n + 2].copy_from_slice(&[27, shift]);
                out[n + 2..n + 4].copy_from_slice(&(code & 0x7f7f).to_be_bytes());
                n += 4;
            } else {
                if state & 2 == 0 {
                    out[..4].copy_from_slice(match k {
                        CN_GB => b"\x1b$)A",
                        CN_CNS => b"\x1b$)G",
                        _ => b"\x1b$)C",
                    });
                    n = 4;
                    state |= 2;
                }
                if state & 1 == 0 {
                    out[n] = 14;
                    n += 1;
                    state |= 1;
                }
                out[n..n + 2].copy_from_slice(&(code & 0x7f7f).to_be_bytes());
                n += 2;
            }
            if !emit(&out[..n]) {
                return false;
            }
            self.0 = state;
            return true;
        }
        let bytes = code.unwrap_or(0).to_be_bytes();
        let pair = [bytes[0] & 127, bytes[1]];
        let (mode, data) = match code {
            Some(0..=127) => (ASCII, &bytes[1..]),
            Some(0x100..=0x1ff) => (KANA, &bytes[1..]),
            Some(0x200..=0x2ff) => (ROMAN, &bytes[1..]),
            Some(0x8000..) => (EXTRA, &pair[..]),
            Some(_) => (MAIN, &pair[..]),
            None => (
                if replacement.len() == 1 { ASCII } else { MAIN },
                replacement,
            ),
        };
        if self.0 != mode {
            let shift: &[u8] = match mode {
                ROMAN => b"\x1b(J",
                KANA => b"\x1b(I",
                MAIN => b"\x1b$B",
                EXTRA => b"\x1b$(D",
                _ => RESET,
            };
            if !emit(shift) {
                return false;
            }
            self.0 = mode;
        }
        emit(data)
    }
    pub fn finish(&mut self, k: i32, mut emit: impl FnMut(&[u8]) -> bool) -> bool {
        if k < KR && self.0 != ASCII && !emit(RESET) {
            return false;
        }
        self.0 = ASCII;
        true
    }
}
