//! UTF-16 paragraph and line rules shared by java.text.Bidi and AWT.
use unicode_bidi::{BidiClass::*, Level, bidi_class, utf16::ParagraphBidiInfo};

pub fn line_levels(text: &[u16], levels: &mut [u8], mut base: u8) -> u8 {
    // L1 resets trailing whitespace at the new line boundary.
    for (class, n) in classes(text).zip(levels.iter_mut()).rev() {
        if !matches!(
            class,
            WS | S | B | BN | FSI | LRI | RLI | PDI | LRE | RLE | LRO | RLO | PDF
        ) {
            break;
        }
        *n = base;
    }
    let parity = levels[0] & 1;
    if levels.iter().all(|n| n & 1 == parity) {
        base = (base + 1 - parity) & !1 | parity;
        levels.fill(base);
    }
    base
}

fn classes(
    text: &[u16],
) -> impl DoubleEndedIterator<Item = unicode_bidi::BidiClass> + ExactSizeIterator + '_ {
    text.iter()
        .map(|&c| char::from_u32(c as u32).map(bidi_class).unwrap_or(L))
}

pub fn base_level(text: &[u16], flags: i32) -> u8 {
    if !matches!(flags, -2 | -1) {
        return u8::from(flags == 1);
    }
    let mut isolates = 0usize;
    for ch in char::decode_utf16(text.iter().copied()) {
        match ch.map(bidi_class).unwrap_or(L) {
            LRI | RLI | FSI => isolates += 1,
            PDI => isolates = isolates.saturating_sub(1),
            B => break,
            L if isolates == 0 => return 0,
            R | AL if isolates == 0 => return 1,
            _ => {}
        }
    }
    (flags & 1) as u8
}

pub fn resolve(text: &[u16], base: u8) -> Vec<u8> {
    if text.is_empty() {
        return vec![];
    }
    let info = ParagraphBidiInfo::new(text, Some(Level::new(base).unwrap()));
    info.reordered_levels(0..text.len())
        .iter()
        .map(Level::number)
        .collect()
}

// Shared by java.text.Bidi and the attributed TextLayout shaper. Negative
// Java embedding levels override direction, positive levels resolve a run.
pub fn apply_embeddings(text: &[u16], base: u8, embeddings: &[u8], levels: &mut [u8]) {
    let mut start = 0;
    for run in embeddings.chunk_by(|a, b| a == b) {
        let end = start + run.len();
        let signed = run[0] as i8;
        let magnitude = signed.unsigned_abs();
        let explicit = if magnitude > 125 { base } else { magnitude };
        if signed < 0 {
            levels[start..end].fill(explicit);
        } else if explicit != 0 {
            levels[start..end].copy_from_slice(&resolve(&text[start..end], explicit));
        }
        start = end;
    }
}

pub fn whitespace(c: u16) -> bool {
    matches!(c,9..=13|28..=32|0x1680|0x2000..=0x2006|0x2008..=0x200a|0x2028|0x2029|0x205f|0x3000)
}
