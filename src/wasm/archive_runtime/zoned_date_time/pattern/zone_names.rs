//! Shared OpenJDK zone labels and parse targets. See tests/generators/zone_names.py.
use flate2::bufread::ZlibDecoder;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    io::Read,
    sync::{Arc, Mutex, OnceLock},
};

const DATA: &[u8] = include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/zone-names.bin"));

fn inflate(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    ZlibDecoder::new(bytes).read_to_end(&mut output).expect("embedded zone names");
    output
}

struct Profile {
    mask: u8,
    offsets: Box<[usize]>,
}

struct Index {
    data: &'static [u8],
    zones: Vec<&'static str>,
    ids: HashMap<&'static str, usize>,
    pages: Vec<usize>,
    profiles: HashMap<&'static str, Vec<Profile>>,
}

fn index() -> &'static Index {
    static HEADER: OnceLock<String> = OnceLock::new();
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| {
        let size = u32::from_le_bytes(DATA[..4].try_into().unwrap()) as usize;
        let mut lines = HEADER.get_or_init(|| {
            String::from_utf8(inflate(&DATA[4..4 + size])).unwrap()
        }).lines();
        let zones: Vec<_> = lines.next().unwrap().split('\t').collect();
        let ids = zones.iter().enumerate().map(|(i, &name)| (name, i)).collect();
        let offsets = |text: &str| text.split(',').map(|v| v.parse().unwrap()).collect::<Vec<usize>>();
        let pages = offsets(lines.next().unwrap());
        let mut profiles = HashMap::<_, Vec<Profile>>::new();
        for row in lines {
            let mut fields = row.split('\t');
            let mask = u8::from_str_radix(fields.next().unwrap(), 16).unwrap();
            let tag = fields.next().unwrap();
            let offsets = offsets(fields.next().unwrap()).into_boxed_slice();
            profiles.entry(tag).or_default().push(Profile { mask, offsets });
        }
        Index { data: &DATA[4 + size..], zones, ids, pages, profiles }
    })
}

// Cache decoded blocks by offset, independent of the requesting locale and
// release. Never hold the mutex while decompressing or resolving a parent.
struct Cache<K, V>(Mutex<VecDeque<(K, Arc<V>)>>);

impl<K: Eq, V> Cache<K, V> {
    const fn new() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }

    fn get(&self, key: K, capacity: usize, build: impl FnOnce() -> V) -> Arc<V> {
        let mut entries = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = entries.iter().position(|(k, _)| *k == key) {
            let entry = entries.remove(i).unwrap();
            let value = entry.1.clone();
            entries.push_front(entry);
            return value;
        }
        drop(entries);
        let value = Arc::new(build());
        let mut entries = self.0.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|(k, _)| *k != key);
        entries.push_front((key, value.clone()));
        entries.truncate(capacity);
        value
    }
}

fn number(bytes: &mut &[u8]) -> usize {
    let mut n = 0;
    for shift in (0..usize::BITS).step_by(7) {
        let b = bytes[0];
        *bytes = &bytes[1..];
        n |= usize::from(b & 127) << shift;
        if b < 128 { return n; }
    }
    unreachable!("invalid embedded zone delta")
}

fn column(offset: usize) -> Arc<Vec<u32>> {
    static COLUMNS: Cache<usize, Vec<u32>> = Cache::new();
    COLUMNS.get(offset, 32, || {
        let block = &index().data[offset..];
        let parent = i32::from_le_bytes(block[..4].try_into().unwrap());
        let mut values = if parent < 0 {
            vec![0; index().zones.len()]
        } else {
            (*column(parent as usize)).clone()
        };
        let bytes = inflate(&block[4..]);
        let mut rest = bytes.as_slice();
        let (mut pos, mut value) = (0, 0i32);
        while !rest.is_empty() {
            pos += number(&mut rest);
            let delta = number(&mut rest) as i32;
            value += (delta >> 1) ^ -(delta & 1);
            values[pos - 1] = value as u32;
        }
        values
    })
}

struct Page {
    text: String,
    starts: Vec<usize>,
}

fn label(id: u32) -> String {
    static PAGES: Cache<usize, Page> = Cache::new();
    let id = id as usize - 1;
    let offset = index().pages[id / 512];
    let page = PAGES.get(offset, 16, || {
        let mut text = String::from_utf8(inflate(&index().data[offset..])).unwrap();
        text.push('\n');
        let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
        Page { text, starts }
    });
    let i = id % 512;
    page.text[page.starts[i]..page.starts[i + 1] - 1].to_owned()
}

fn profile(release: i32, kind: char, tag: &str) -> Option<&'static [usize]> {
    let bit = match release { 8 => 1, 11 => 2, 17 => 4, 21 => 8, 25 => 16, _ => return None };
    let list = index().profiles.get(format!("{kind}{tag}").as_str())?;
    Some(&list.iter().find(|p| p.mask & bit != 0)?.offsets)
}

pub fn display(release: i32, kind: char, tag: &str, zone: &str, style: usize) -> Option<String> {
    let offsets = profile(release, kind, tag)?;
    let zone = *index().ids.get(zone)?;
    let id = column(*offsets.get(style)?)[zone];
    (id != 0).then(|| label(id))
}

// Preferred zones overwrite earlier entries in DateFormatSymbols order.
// The display-name dictionary is sorted by ID, so it cannot recover this
// ordering. Share the original rows across locales with identical orders.
pub(super) fn preferred<'a>(release: i32, tag: &str, ids: &'a [String]) -> Vec<&'a str> {
    if release >= 25 && ids.len() > 1 {
        static DATA: OnceLock<String> = OnceLock::new();
        static ORDERS: OnceLock<HashMap<&str, &str>> = OnceLock::new();
        let orders = ORDERS.get_or_init(|| {
            let rows = DATA.get_or_init(|| {
                let bytes = include_bytes!("../../../../runtime_data/zone-order-25.zlib");
                String::from_utf8(inflate(bytes)).unwrap()
            });
            let mut orders = HashMap::new();
            for row in rows.lines() {
                let (tags, order) = row.split_once('\t').unwrap();
                orders.extend(tags.split(',').map(|tag| (tag, order)));
            }
            orders
        });
        if let Some(&order) = orders.get(tag) {
            let selected: std::collections::HashSet<_> = ids.iter().map(String::as_str).collect();
            return order.split('\t').rev()
                .filter(|&zone| selected.contains(zone))
                .collect();
        }
    }
    ids.iter().map(String::as_str).collect()
}

type Candidates = Vec<(Box<[u16]>, u32)>;

pub(super) fn parse(release: i32, tag: &str, short: bool, input: &[u16], insensitive: bool)
    -> Option<(usize, &'static str, bool)>
{
    static REVERSE: Cache<[usize; 6], Candidates> = Cache::new();
    let offsets = profile(release, 'F', tag)?;
    let key = std::array::from_fn(|i| offsets[i * 2 + usize::from(short)]);
    let names = REVERSE.get(key, 4, || {
        let mut targets = BTreeMap::new();
        for i in 0..3 {
            let names = column(key[i]);
            let ids = column(key[i + 3]);
            for (&name, &id) in names.iter().zip(ids.iter()) {
                if id != 0 { targets.insert(name, id); }
            }
        }
        // Walk in dictionary order to decode each label page only once.
        let mut candidates: Candidates = targets.into_iter()
            .map(|(name, id)| (label(name).encode_utf16().collect(), id)).collect();
        candidates.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        candidates
    });
    for (name, target) in names.iter() {
        if let Some(prefix) = input.get(..name.len())
            && (prefix == name.as_ref() || insensitive && super::insensitive_eq(prefix, name))
        {
            let value = (*target - 1) as usize;
            return Some((name.len(), index().zones[value / 2], value & 1 != 0));
        }
    }
    None
}

#[cfg(feature = "compiler")]
pub fn select_profiles(
    set: &crate::java::binary_archive::LocaleSelection,
) -> std::io::Result<Vec<u8>> {
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    fn compress(input: &[u8]) -> std::io::Result<Vec<u8>> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(input)?;
        encoder.finish()
    }
    fn varint(out: &mut Vec<u8>, mut value: u32) {
        while value >= 128 {
            out.push(value as u8 | 128);
            value >>= 7;
        }
        out.push(value as u8);
    }

    // The first six F columns contain label IDs. The last six contain
    // parse targets, which refer to the global time zone list.
    let profiles: BTreeMap<_, _> = index()
        .profiles
        .iter()
        .filter(|(tag, _)| set.retains_tag(&tag[1..]))
        .collect();
    let mut labels = BTreeMap::new();
    let mut offsets = BTreeMap::new();
    for list in profiles.values() {
        for profile in list.iter() {
            for (slot, &offset) in profile.offsets.iter().enumerate() {
                offsets.insert((offset, slot < 6), 0);
            }
        }
    }
    for &(offset, names) in offsets.keys() {
        if names {
            for &id in column(offset).iter().filter(|&&id| id != 0) {
                labels.insert(id, 0u32);
            }
        }
    }
    let mut data = Vec::new();
    let mut pages = Vec::new();
    let mut page = Vec::new();
    for (n, (&old, new)) in labels.iter_mut().enumerate() {
        *new = n as u32 + 1;
        if page.len() == 512 {
            pages.push(data.len().to_string());
            data.extend(compress(page.join("\n").as_bytes())?);
            page.clear();
        }
        page.push(label(old));
    }
    pages.push(data.len().to_string());
    data.extend(compress(page.join("\n").as_bytes())?);
    // Re-encode selected columns without references to discarded parents.
    for (&(old, names), new) in &mut offsets {
        *new = data.len();
        let mut encoded = Vec::new();
        let (mut pos, mut last) = (0, 0i32);
        for (i, &value) in column(old).iter().enumerate().filter(|(_, v)| **v != 0) {
            let id = if names { labels[&value] } else { value } as i32;
            varint(&mut encoded, (i + 1 - pos) as u32);
            let diff = id - last;
            varint(&mut encoded, ((diff << 1) ^ (diff >> 31)) as u32);
            (pos, last) = (i + 1, id);
        }
        data.extend((-1i32).to_le_bytes());
        data.extend(compress(&encoded)?);
    }
    let mut header = format!("{}\n{}\n", index().zones.join("\t"), pages.join(","));
    for (tag, list) in profiles {
        for profile in list {
            let cols = profile
                .offsets
                .iter()
                .enumerate()
                .map(|(i, &off)| offsets[&(off, i < 6)].to_string())
                .collect::<Vec<_>>();
            header.push_str(&format!("{:x}\t{tag}\t{}\n", profile.mask, cols.join(",")));
        }
    }
    let header = compress(header.as_bytes())?;
    let mut result = (header.len() as u32).to_le_bytes().to_vec();
    result.extend(header);
    result.extend(data);
    Ok(result)
}
