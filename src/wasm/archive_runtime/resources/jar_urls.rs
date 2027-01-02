//! The URL table shares the resource block cache with its JARs.
use super::{Builder, Result, Store, ensure};
use crate::wasm::archive_runtime::web;
use bytes::Buf;
use std::{cmp::Ordering, collections::BTreeMap};

const HEADER: usize = 4;
// URL length, offset, archive key and handler kind. 0 is an ordinary JAR,
// 1 selects a Boot runtime version and 2 is a nested JAR
// without a version header, 3 a directory and 4 an external JAR root.
// JarUrlLookup adds one
// to reserve zero for misses in the Wasm URL_FILE field. Bit 3 records
// the multi-release status of the enclosing archive, not the nested entry.
const ROW: usize = 4 + 4 + 8 + 1;

impl Builder {
    pub(crate) fn jar_urls(
        &mut self,
        archives: Vec<(Option<String>, i64)>,
        boot: bool,
        versioned: &std::collections::HashSet<&str>,
        container_versioned: impl Fn(&str) -> bool,
    ) -> Result<i64> {
        // Match class path order on collisions. Sorting by length first
        // lets the reader skip unrelated names without opening their blocks.
        let mut entries = BTreeMap::new();
        for (source, key) in archives {
            let path = source.as_deref();
            let nested = match path {
                Some(path)
                    if boot
                        && (path.starts_with("@external/nested/root/")
                            || (!web::boot_nested_archive(path) && versioned.contains(path))) =>
                {
                    4
                }
                Some(path) if boot && web::boot_nested_archive(path) => {
                    let kind = if path.ends_with('/') {
                        3u8
                    } else if versioned.contains(path) {
                        1
                    } else {
                        2
                    };
                    kind | (u8::from(container_versioned(path)) << 3)
                }
                _ => 0,
            };
            let mut add = |url: String| {
                entries.entry((url.len(), url)).or_insert((key, nested));
            };
            add(web::deployment_address(path));
            if boot && let Some(path) = path {
                add(web::nested_address(path));
            }
        }
        let mut data = u32::try_from(entries.len())?.to_le_bytes().to_vec();
        let mut offset = HEADER + entries.len() * ROW;
        for ((len, _), (key, nested)) in &entries {
            data.extend(u32::try_from(*len)?.to_le_bytes());
            data.extend(u32::try_from(offset)?.to_le_bytes());
            data.extend(key.to_le_bytes());
            data.push(*nested);
            offset += len;
        }
        for ((_, url), _) in entries {
            data.extend_from_slice(url.as_bytes());
        }
        self.index(data, 0)
    }
}

impl Store {
    pub fn jar_url(&self, index: i64, url: &[u16]) -> Result<Option<(i64, bool)>> {
        Ok(self
            .jar_url_kind(index, url)?
            .map(|(key, kind)| (key, kind != 0)))
    }

    pub fn jar_url_kind(&self, index: i64, url: &[u16]) -> Result<Option<(i64, u8)>> {
        let mut records = super::lock_unpoisoned(&self.records);
        let mut lo = 0;
        let mut hi = records.read(index, 0, HEADER)?.get_u32_le() as usize;
        ensure!(
            hi <= (records.length(index)? - HEADER) / ROW,
            "truncated JAR URL index"
        );
        let names = HEADER + hi * ROW;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let mut row = records.read(index, HEADER + mid * ROW, ROW)?;
            let len = row.get_u32_le() as usize;
            let offset = row.get_u32_le() as usize;
            let mut order = len.cmp(&url.len());
            if order == Ordering::Equal {
                ensure!(offset >= names, "invalid JAR URL offset");
                // Both URL encoders escape non-ASCII bytes. Compare Java
                // code units directly, including malformed surrogate pairs.
                let name = records.read(index, offset, len)?;
                order = name.iter().copied().map(u16::from).cmp(url.iter().copied());
            }
            match order {
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
                Ordering::Equal => {
                    let key = row.get_i64_le();
                    let flag = row.get_u8();
                    ensure!(matches!(flag, 0..=4 | 9..=11), "invalid JAR URL flag");
                    return Ok(Some((key, flag)));
                }
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_and_precedence_across_blocks() -> Result<()> {
        let mut pack = Builder::default();
        let mut archives = vec![
            (None, 1),
            (Some(".".into()), 2),
            (Some("@external/a b.jar".into()), 3),
        ];
        for n in 0..6000 {
            archives.push((Some(format!("BOOT-INF/lib/日本 {n}.jar")), -n));
        }
        let index = pack.jar_urls(archives, true, &Default::default(), |_| false)?;
        pack.reference_index(index);
        let mut store = Store::default();
        store.register(&pack.finish()?.unwrap())?;
        let lookup = |url: &str| store.jar_url(index, &url.encode_utf16().collect::<Vec<_>>());
        assert_eq!(lookup("unjw:/deployment")?, Some((1, false)));
        assert_eq!(
            lookup(&web::nested_address("@external/a b.jar"))?,
            Some((3, false))
        );
        for n in [0, 10, 1234, 5999] {
            let path = format!("BOOT-INF/lib/日本 {n}.jar");
            for url in [
                web::deployment_address(Some(&path)),
                web::nested_address(&path),
            ] {
                assert_eq!(lookup(&url)?, Some((-n, true)));
            }
        }
        assert_eq!(
            lookup(&web::nested_address("BOOT-INF/lib/日本 6000.jar"))?,
            None
        );
        assert_eq!(lookup("file:/mounted.jar")?, None);
        Ok(())
    }

    #[test]
    fn rejects_truncated_rows() -> Result<()> {
        let mut pack = Builder::default();
        let index = pack.index(u32::MAX.to_le_bytes().to_vec(), 0)?;
        pack.reference_index(index);
        let mut store = Store::default();
        store.register(&pack.finish()?.unwrap())?;
        assert!(store.jar_url(index, &[]).is_err());
        Ok(())
    }
}
