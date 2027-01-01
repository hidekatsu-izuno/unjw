/*
 * Copyright (c) 1997, 2025, Oracle and/or its affiliates. All rights reserved.
 * Copyright (c) 1996, 2023, Oracle and/or its affiliates. All rights reserved.
 * SPDX-License-Identifier: GPL-2.0-only WITH Classpath-exception-2.0
 *
 * (C) Copyright Taligent, Inc. 1996, 1997 - All Rights Reserved
 * (C) Copyright IBM Corp. 1996-1998 - All Rights Reserved
 *
 * The original version of this source code and documentation is copyrighted
 * and owned by Taligent, Inc., a wholly-owned subsidiary of IBM. These
 * materials are provided under terms of a License Agreement between Taligent
 * and Sun. This technology is protected by multiple US and International
 * patents. This notice and attribution to Taligent may not be removed.
 * Taligent is a registered trademark of Taligent, Inc.
 */

//! Locale-backed Java collation adapted from OpenJDK's RuleBasedCollator and
//! CollationElementIterator.

mod data;

use std::{borrow::Cow, cmp::Ordering};

#[cfg(feature = "compiler")]
pub use data::select_profiles;
use data::{CONTRACTION, EXPANSION, UNMAPPED};
pub use data::{Data, Profile, Table, for_release};
use icu_normalizer::DecomposingNormalizerBorrowed as Normalizer;

const UNMAPPED_WEIGHT: u32 = 0x7fff_0000;
const PRIMARY: i32 = 0;
const SECONDARY: i32 = 1;
const TERTIARY: i32 = 2;
const IDENTICAL: i32 = 3;

fn normalize(text: &[u16], mode: i32) -> Cow<'_, [u16]> {
    let normalizer = match mode {
        1 => Normalizer::new_nfd(),
        2 => Normalizer::new_nfkd(),
        _ => return Cow::Borrowed(text),
    };
    if text.iter().all(|&unit| unit < 128) {
        return Cow::Borrowed(text);
    }
    let append = |output: &mut Vec<u16>, text: &[u16]| {
        let characters = char::decode_utf16(text.iter().copied())
            .map(|value| value.expect("normalizing an intact UTF-16 span"));
        for ch in normalizer.normalize_iter(characters) {
            output.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
        }
    };
    let mut index = 0;
    let mut start = 0;
    let mut preserved = Vec::new();
    while index < text.len() {
        let (code_point, width) = character(&text[index..]);
        if (0xd800..=0xdfff).contains(&code_point) {
            append(&mut preserved, &text[start..index]);
            preserved.push(text[index]);
            start = index + 1;
        }
        index += width;
    }
    append(&mut preserved, &text[start..]);
    Cow::Owned(preserved)
}

fn character(text: &[u16]) -> (u32, usize) {
    let first = u32::from(text[0]);
    if (0xd800..=0xdbff).contains(&first)
        && let Some(second @ 0xdc00..=0xdfff) = text.get(1).copied().map(u32::from)
    {
        return (0x10000 + ((first - 0xd800) << 10) + second - 0xdc00, 2);
    }
    (first, 1)
}

fn weight(table: &Table, text: &[u16], code_point: u32, width: usize) -> (u32, usize) {
    let weight = table.weight(code_point);
    if (CONTRACTION..UNMAPPED).contains(&weight) {
        let candidates = &table.contractions[(weight - CONTRACTION) as usize];
        // For equal-length candidates OpenJDK uses the last matching entry.
        return candidates
            .iter()
            .skip(1)
            .filter(|candidate| candidate.text.len() > 1 && text.starts_with(&candidate.text))
            .max_by_key(|candidate| candidate.text.len())
            .map_or((candidates[0].weight, width), |candidate| {
                (candidate.weight, candidate.text.len())
            });
    }
    (weight, width)
}

// Borrow expansions and unmapped UTF-16 spans so comparison can stop at
// the first decisive primary weight without materializing either sequence.
fn elements<'a>(
    table: &'a Table,
    text: &'a [u16],
    strength: i32,
) -> impl Iterator<Item = u32> + 'a {
    positioned_elements(table, text, strength).map(|(order, _)| order)
}

// Report the input boundary after consuming the source sequence. Extra
// weights in an expansion share the same boundary.
fn positioned_elements<'a>(
    table: &'a Table,
    mut text: &'a [u16],
    strength: i32,
) -> impl Iterator<Item = (u32, usize)> + 'a {
    let len = text.len();
    let mask = match strength {
        PRIMARY => 0xffff_0000,
        SECONDARY => 0xffff_ff00,
        _ => u32::MAX,
    };
    let mut expansion: &[u32] = &[];
    let mut unmapped: &[u16] = &[];
    let mut deferred = None;
    std::iter::from_fn(move || {
        loop {
            if let Some((&entry, rest)) = expansion.split_first() {
                expansion = rest;
                return Some((entry & mask, len - text.len()));
            }
            if let Some((&unit, rest)) = unmapped.split_first() {
                unmapped = rest;
                return Some((u32::from(unit) << 16, len - text.len()));
            }
            let (prefix, order) = if let Some(vowel) = deferred.take() {
                vowel
            } else {
                if text.is_empty() {
                    return None;
                }
                let (code_point, width) = character(text);
                let (order, length) = weight(table, text, code_point, width);
                let (prefix, rest) = text.split_at(length);
                let mut current = (prefix, order);
                text = rest;
                // Thai and Lao preposed vowels follow the entire consonant expansion.
                if table.reorder && order != UNMAPPED && !rest.is_empty() {
                    let (next, width) = character(rest);
                    if matches!(
                        (code_point, next),
                        (0x0e40..=0x0e44, 0x0e01..=0x0e2e) | (0x0ec0..=0x0ec4, 0x0e81..=0x0eae)
                    ) {
                        let (primary, length) = weight(table, rest, next, width);
                        let (consonant, remaining) = rest.split_at(length);
                        text = remaining;
                        deferred = Some(current);
                        current = (consonant, primary);
                    }
                }
                current
            };
            match order {
                UNMAPPED => {
                    unmapped = prefix;
                    return Some((UNMAPPED_WEIGHT, len - text.len()));
                }
                EXPANSION..CONTRACTION => {
                    expansion = &table.expansions[(order - EXPANSION) as usize];
                }
                _ => return Some((order & mask, len - text.len())),
            }
        }
    })
}

/// Return unmasked orders and source UTF-16 end offsets for Java's
/// CollationElementIterator. NormalizerBase retains the start of a segment
/// until all its decomposed characters have been consumed.
pub fn ordered_offsets(table: &Table, text: &[u16], mode: i32) -> Vec<(u32, usize)> {
    if mode == 0 || text.iter().all(|&ch| ch < 128) {
        return positioned_elements(table, text, TERTIARY).collect();
    }
    use unicode_general_category::{GeneralCategory as G, get_general_category};
    let mut normalized = Vec::new();
    let mut boundaries = vec![0usize];
    let mut start = 0;
    while start < text.len() {
        let mut end = start + character(&text[start..]).1;
        while end < text.len() {
            let (ch, width) = character(&text[end..]);
            if !matches!(
                char::from_u32(ch).map(get_general_category),
                Some(G::NonspacingMark | G::SpacingMark | G::EnclosingMark)
            ) {
                break;
            }
            end += width;
        }
        normalized.extend_from_slice(&normalize(&text[start..end], mode));
        boundaries.resize(normalized.len(), start);
        boundaries.push(end);
        start = end;
    }
    positioned_elements(table, &normalized, TERTIARY)
        .map(|(order, end)| (order, boundaries[end]))
        .collect()
}

fn primary(order: u32) -> u16 {
    (order >> 16) as u16
}

fn secondary(order: u32) -> u16 {
    ((order >> 8) & 0xff) as u16
}

fn tertiary(order: u32) -> u16 {
    (order & 0xff) as u16
}

fn sign(order: Ordering) -> i32 {
    match order {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

// Compare the most significant level lazily. For primary ties use the
// same level ordering as CollationKey, including ignorable elements and
// French secondary weights which cannot be compared pairwise.
pub fn compare(table: &Table, left: &[u16], right: &[u16], strength: i32, mode: i32) -> i32 {
    if left == right {
        return 0;
    }
    let left = normalize(left, mode);
    let right = normalize(right, mode);
    let primaries = |order| {
        let weight = primary(order);
        (weight != 0).then_some(weight.wrapping_add(1))
    };
    let order = elements(table, &left, PRIMARY)
        .filter_map(primaries)
        .cmp(elements(table, &right, PRIMARY).filter_map(primaries));
    if order != Ordering::Equal || strength == PRIMARY {
        return sign(order);
    }
    // Both inputs are normalized already.
    let level = strength.min(TERTIARY);
    let order = key(table, &left, level, 0).cmp(&key(table, &right, level, 0));
    if order != Ordering::Equal || strength != IDENTICAL {
        return sign(order);
    }
    // RuleBasedCollator breaks identical-weight ties with String.compareTo,
    // which returns the actual UTF-16 difference, including its magnitude.
    left.iter()
        .zip(right.iter())
        .find(|(a, b)| a != b)
        .map_or_else(
            || left.len() as i32 - right.len() as i32,
            |(&a, &b)| i32::from(a) - i32::from(b),
        )
}

pub fn key(table: &Table, text: &[u16], strength: i32, mode: i32) -> Vec<u16> {
    let text = normalize(text, mode);
    let mut primaries = Vec::with_capacity(text.len());
    let mut secondaries = Vec::new();
    let mut tertiaries = Vec::new();
    let mut last_secondary = 0;
    for order in elements(table, &text, strength) {
        let (primary, secondary, tertiary) = (primary(order), secondary(order), tertiary(order));
        if primary != 0 {
            primaries.push(primary.wrapping_add(1));
            if strength >= SECONDARY {
                if table.french {
                    secondaries[last_secondary..].reverse();
                }
                secondaries.push(secondary + 1);
                last_secondary = secondaries.len();
            }
            if strength >= TERTIARY {
                tertiaries.push(tertiary + 1);
            }
        } else {
            if strength >= SECONDARY && secondary != 0 {
                secondaries.push(secondary + table.max_secondary + 1);
            }
            if strength >= TERTIARY && tertiary != 0 {
                tertiaries.push(tertiary + table.max_tertiary + 1);
            }
        }
    }
    if table.french {
        secondaries[last_secondary..].reverse();
        secondaries.reverse();
    }
    primaries.push(0);
    primaries.extend(secondaries);
    primaries.push(0);
    primaries.extend(tertiaries);
    if strength == IDENTICAL {
        primaries.push(0);
        primaries.extend_from_slice(&text);
    }
    primaries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::JavaVersion;

    #[test]
    fn identical_ties_return_string_compare_to_difference() {
        for version in JavaVersion::ALL {
            let data = for_release(version);
            let root = data.table(data.profiles["___"].table).unwrap();
            let composed = ['å' as u16];
            let decomposed = ['a' as u16, 0x030a];
            assert_eq!(compare(root, &composed, &decomposed, TERTIARY, 0), 0);
            assert_eq!(compare(root, &composed, &decomposed, IDENTICAL, 0), 132);
            assert_eq!(compare(root, &decomposed, &composed, IDENTICAL, 0), -132);
            assert_eq!(compare(root, &composed, &decomposed, IDENTICAL, 1), 0);
        }
    }
}
