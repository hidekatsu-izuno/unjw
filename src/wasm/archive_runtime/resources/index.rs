//! Only the guest's four lookup segments are optional. Body tables, links,
//! and host-visible archive metadata are registered independently.
use super::*;

const WIDTH: usize = 9;

pub(super) struct Pending {
    hash: [u8; 32],
    bytes: Vec<u8>,
    rows: usize,
    referenced: bool,
}

impl Pending {
    fn key(&self) -> i64 {
        i64::from_le_bytes(self.hash[..8].try_into().unwrap())
    }
}

impl Builder {
    pub(crate) fn index(&mut self, bytes: Vec<u8>, rows: usize) -> Result<i64> {
        // The generated code needs a stable key before the linker knows which
        // helper functions survive. Keep this domain separate from Payload.
        let mut digest = unjw_crypto::Sha256::new()?;
        digest.update(b"unjw-resource-index-v1")?;
        digest.update(&bytes)?;
        let pending = Pending {
            hash: digest.finish()?,
            bytes,
            rows,
            referenced: false,
        };
        let key = pending.key();
        self.indexes.push(pending);
        Ok(key)
    }

    pub(crate) fn reference_index(&mut self, key: i64) {
        for index in &mut self.indexes {
            if index.key() == key {
                index.referenced = true;
            }
        }
    }

    pub(super) fn pack_indexes(&mut self) -> Result<()> {
        for index in std::mem::take(&mut self.indexes) {
            if !index.referenced {
                continue;
            }
            let mut payload = Payload::default();
            if index.rows == 0 {
                payload.bytes(self, &index.bytes)?;
            } else {
                ensure!(
                    index.bytes.len() % 4 == 0 && index.rows <= index.bytes.len() / (WIDTH * 4),
                    "invalid resource index layout"
                );
                // Never split a row. The trailing vector of references is a
                // separate column, with its own initial value in each block.
                let mut rows = index.rows;
                let per_block = BLOCK / (WIDTH * 4);
                for bytes in index.bytes.chunks(per_block * WIDTH * 4) {
                    let count = rows.min(per_block);
                    payload.push(self.index_block(bytes, count)?, bytes.len())?;
                    rows -= count;
                }
            }
            payload.finish_hash(self, index.hash)?;
        }
        Ok(())
    }

    fn index_block(&mut self, bytes: &[u8], rows: usize) -> Result<u32> {
        if bytes.len() < 64 {
            return self.block(RAW, bytes, bytes);
        }
        let hash = sha256(bytes)?;
        for kind in [RAW, INDEX_DELTA] {
            if let Some(&id) = self.ids.get(&(kind, hash)) {
                return Ok(id);
            }
        }
        let plain = block::compress(bytes);
        let delta = block::compress(&transform(bytes, rows));
        if delta.len() < plain.len().min(bytes.len()) {
            self.store_block(INDEX_DELTA, hash, bytes, bytes.len() + 4, &delta)
        } else {
            let stored = if plain.len() < bytes.len() {
                &plain
            } else {
                bytes
            };
            self.store_block(RAW, hash, bytes, bytes.len(), stored)
        }
    }
}

// Visit the original word offsets in column order, then the flat tail.
fn columns(rows: usize, words: usize) -> impl Iterator<Item = impl Iterator<Item = usize>> {
    let end = rows * WIDTH;
    (0..=WIDTH).map(move |column| {
        if column == WIDTH {
            (end..words).step_by(1)
        } else {
            (column..end).step_by(WIDTH)
        }
    })
}

fn transform(bytes: &[u8], rows: usize) -> Vec<u8> {
    let words = bytes.len() / 4;
    let mut plan = vec![0; bytes.len() + 4];
    plan[..4].copy_from_slice(&(rows as u32).to_le_bytes());
    let mut i = 4;
    for column in columns(rows, words) {
        let mut previous = 0;
        for word in column {
            let value = u32::from_le_bytes(bytes[4 * word..4 * word + 4].try_into().unwrap());
            let delta = value.wrapping_sub(previous).to_le_bytes();
            for byte in 0..4 {
                plan[i + byte * words] = delta[byte];
            }
            previous = value;
            i += 1;
        }
    }
    plan
}

pub(super) fn restore(plan: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut input = Input(plan);
    let rows = input.size()?;
    let words = size / 4;
    ensure!(
        size % 4 == 0 && size == input.0.len() && rows <= words / WIDTH,
        "invalid resource index layout"
    );
    let mut bytes = vec![0; size];
    let mut i = 0;
    for column in columns(rows, words) {
        let mut value = 0u32;
        for word in column {
            let delta = std::array::from_fn(|byte| input.0[i + byte * words]);
            value = value.wrapping_add(u32::from_le_bytes(delta));
            bytes[4 * word..4 * word + 4].copy_from_slice(&value.to_le_bytes());
            i += 1;
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_referenced_indexes_are_stored_and_restore_across_blocks() -> Result<()> {
        let mut builder = Builder::default();
        let unused = builder.index(b"names".to_vec(), 0)?;
        let rows = 9000;
        let mut bytes = Vec::new();
        for row in 0..rows as u32 {
            for value in [row * 37, 8, row * 19, 0, u32::MAX - row, 0, 1, 2, 0] {
                bytes.extend(value.to_le_bytes());
            }
        }
        for value in 0..70000u32 {
            bytes.extend(value.wrapping_mul(93017).to_le_bytes());
        }
        let key = builder.index(bytes.clone(), rows)?;
        builder.reference_index(key);
        let mut store = Store::default();
        store.register(&builder.finish()?.unwrap())?;
        assert!(store.length(unused).is_err());
        let records = store.records.lock().unwrap();
        assert!(records.blocks.len() > 2);
        assert_eq!(records.blocks[0].kind, INDEX_DELTA | COMPRESSED);
        assert!(records.blocks.iter().all(|b| b.size <= BLOCK));
        drop(records);
        assert_eq!(store.read(key, 0, bytes.len())?, bytes);
        assert_eq!(
            store.read(key, BLOCK - 47, 97)?,
            bytes[BLOCK - 47..BLOCK + 50]
        );
        Ok(())
    }

    #[test]
    fn malformed_columns_are_rejected_and_plain_blocks_can_win() -> Result<()> {
        let bytes = [0; 9 * 4 * 256];
        let mut plan = transform(&bytes, 256);
        assert_eq!(restore(&plan, bytes.len())?, bytes);
        plan[..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(restore(&plan, bytes.len()).is_err());
        assert!(restore(&[], 4).is_err());
        let mut builder = Builder::default();
        let key = builder.index(bytes.to_vec(), 256)?;
        builder.reference_index(key);
        let mut store = Store::default();
        store.register(&builder.finish()?.unwrap())?;
        assert_eq!(
            store.records.lock().unwrap().blocks[0].kind,
            RAW | COMPRESSED
        );
        assert_eq!(store.read(key, 0, bytes.len())?, &bytes[..]);
        Ok(())
    }
}
