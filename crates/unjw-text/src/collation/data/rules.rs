//! Compile a Java rule pattern into the same weight tables as locale data.
use super::super::{character, normalize};
use super::*;

type Parsed<T> = std::result::Result<T, (String, i32)>;

const PRIMARY: u16 = b'<' as u16;
const SECONDARY: u16 = b';' as u16;
const TERTIARY: u16 = b',' as u16;
const IDENTICAL: u16 = b'=' as u16;
const RESET: u16 = b'&' as u16;
const QUOTE: u16 = b'\'' as u16;

struct Entry {
    relation: u16,
    text: Vec<u16>,
    extension: Vec<u16>,
}

fn parse(input: &[u16]) -> Parsed<Vec<Entry>> {
    let mut ordered: Vec<Entry> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut at = 0;
    let mut insert = 0;
    let mut excess = Vec::new();
    let error = |msg: &str, i: usize| {
        (
            format!(
                "{msg}{}",
                String::from_utf16_lossy(&input[i..input.len().min(i + 10)])
            ),
            i as i32,
        )
    };
    while at < input.len() {
        let op = input[at];
        if matches!(op, 9 | 10 | 12 | 13 | 32) {
            at += 1;
            continue;
        }
        if !matches!(op, PRIMARY | TERTIARY | SECONDARY | IDENTICAL | RESET) {
            return Err(error("missing char (=,;<&) : ", at));
        }
        at += 1;
        let mut item = Entry {
            relation: op,
            text: vec![],
            extension: vec![],
        };
        let mut tail = false;
        let mut quoted = false;
        while at < input.len() {
            let ch = input[at];
            if !quoted && matches!(ch, PRIMARY | TERTIARY | SECONDARY | IDENTICAL | RESET) {
                break;
            }
            at += 1;
            if ch == QUOTE {
                if !quoted && input.get(at) == Some(&QUOTE) {
                    at += 1;
                } else {
                    quoted = !quoted;
                    continue;
                }
            } else if !quoted {
                match ch {
                    9 | 10 | 12 | 13 | 32 => continue,
                    47 => {
                        tail = true;
                        continue;
                    }
                    34..=47 | 58..=63 | 91..=96 | 123..=126 => {
                        return Err((
                            format!("Unquoted punctuation character : {ch:x}"),
                            (at - 1) as i32,
                        ));
                    }
                    _ => {}
                }
            }
            if tail {
                item.extension.push(ch)
            } else {
                item.text.push(ch)
            }
        }
        if item.text.is_empty() {
            return Err(error("missing chars (=,;<&): ", at));
        }
        if op == RESET {
            let Some(i) = ordered.iter().rposition(|v| item.text.starts_with(&v.text)) else {
                return Err((
                    format!("couldn't find: &{}", String::from_utf16_lossy(&item.text)),
                    -1,
                ));
            };
            insert = i + 1;
            excess = item.text.split_off(ordered[i].text.len());
            continue;
        }
        if insert > 0
            && ordered[insert - 1].text == item.text
            && ordered[insert - 1].extension == item.extension
        {
            if op == IDENTICAL {
                continue;
            }
            let name = String::from_utf16_lossy(&item.text);
            return Err((
                format!(
                    "The entries {name} and {name} are adjacent in the rules, but have conflicting strengths: A character can't be unequal to itself."
                ),
                -1,
            ));
        }
        if !seen.insert(item.text.clone())
            && let Some(i) = ordered.iter().position(|e| e.text == item.text)
        {
            ordered.remove(i);
            if i < insert {
                insert -= 1;
            }
        }
        if !excess.is_empty() {
            item.extension.splice(..0, excess.drain(..));
        }
        ordered.insert(insert, item);
        insert += 1;
    }
    Ok(ordered)
}

impl Table {
    pub fn from_rules(rules: Vec<u16>) -> Parsed<Self> {
        if rules.is_empty() {
            return Err(("Build rules empty.".into(), 0));
        }
        let mut ordered = parse(&normalize(&rules, 1))?;
        let mut table = Self {
            rules,
            french: false,
            reorder: false,
            max_secondary: 0,
            max_tertiary: 0,
            latin1: [UNMAPPED; 256],
            weights: Weights::default(),
            expansions: vec![],
            contractions: vec![],
        };
        let mut order = 0u32;
        let mut scalars = BTreeMap::new();
        let mut orders = Vec::with_capacity(ordered.len());
        for entry in &mut ordered {
            if entry.text.len() > 1 {
                match entry.text.last() {
                    Some(64) => {
                        table.french = true;
                        entry.text.pop();
                    }
                    Some(33) => {
                        table.reorder = true;
                        entry.text.pop();
                    }
                    _ => {}
                }
            }
            order = match entry.relation {
                PRIMARY => (order + 65536) & 0xffff0000,
                SECONDARY => {
                    if order < 65536 {
                        table.max_secondary += 1;
                    }
                    (order + 256) & 0xffffff00
                }
                TERTIARY => {
                    if order < 65536 {
                        table.max_tertiary += 1;
                    }
                    order + 1
                }
                _ => order,
            };
            if order >= EXPANSION {
                return Err(("Too many collation weights".into(), 0));
            }
            let (point, width) = character(&entry.text);
            if width == entry.text.len() {
                scalars.insert(point, order);
            }
            orders.push(order);
        }
        let mut mapped = BTreeMap::new();
        let mut groups = BTreeMap::<u32, Vec<Candidate>>::new();
        for (entry, mut weight) in ordered.into_iter().zip(orders) {
            if !entry.extension.is_empty() {
                let mut expansion = vec![weight];
                let mut rest = &entry.extension[..];
                while !rest.is_empty() {
                    let (point, width) = character(rest);
                    expansion.push(scalars.get(&point).copied().unwrap_or(point & 65535));
                    rest = &rest[width..];
                }
                weight = EXPANSION + table.expansions.len() as u32;
                table.expansions.push(expansion);
            }
            let (point, width) = character(&entry.text);
            if width == entry.text.len() {
                mapped.insert(point, weight);
            } else {
                // Preserve explicitly ordered precomposed characters when the
                // caller switches off decomposition after construction.
                if let Ok(text) = String::from_utf16(&entry.text) {
                    let mut nfc = icu_normalizer::ComposingNormalizerBorrowed::new_nfc()
                        .normalize_iter(text.chars());
                    if let (Some(value), None) = (nfc.next(), nfc.next()) {
                        mapped.insert(u32::from(value), weight);
                    }
                }
                groups.entry(point).or_default().push(Candidate {
                    text: entry.text,
                    weight,
                });
            }
        }
        for (point, mut group) in groups {
            let weight = mapped
                .insert(point, CONTRACTION + table.contractions.len() as u32)
                .unwrap_or(UNMAPPED);
            group.insert(
                0,
                Candidate {
                    text: Vec::new(),
                    weight,
                },
            );
            table.contractions.push(group);
        }
        for (point, weight) in mapped {
            if point < 256 {
                table.latin1[point as usize] = weight;
            } else {
                table
                    .weights
                    .push(point, weight)
                    .map_err(|e| (e.to_string(), 0))?;
            }
        }
        Ok(table)
    }
}
