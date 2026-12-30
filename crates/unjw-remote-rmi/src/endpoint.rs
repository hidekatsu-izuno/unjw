//! Guest sockets stay subject to the application's network and JSSE policy.
//! Slots are one-based at the boundary. Zero means no slot is available.
const MAX_PEERS: usize = 32;

#[derive(Default)]
pub(super) struct Peers {
    live: u32,
    remaining: u32,
}

impl Peers {
    pub fn begin_round(&mut self, leases: bool) -> i64 {
        self.remaining = self.live;
        if self.live != 0 {
            20
        } else if leases {
            1000
        } else {
            0
        }
    }
    pub fn accept(&mut self) -> i64 {
        let index = self.live.trailing_ones();
        if index as usize == MAX_PEERS {
            return 0;
        }
        self.live |= 1 << index;
        // Service a new peer before any persistent connections.
        i64::from(index + 1)
    }
    pub fn next(&mut self) -> i64 {
        if self.remaining == 0 {
            return 0;
        }
        let index = 31 - self.remaining.leading_zeros();
        self.remaining &= !(1 << index);
        i64::from(index + 1)
    }
    pub fn disconnect(&mut self, slot: u8) -> Option<()> {
        let index = slot.checked_sub(1)?;
        let bit = 1u32.checked_shl(index.into())?;
        self.live &= !bit;
        self.remaining &= !bit;
        Some(())
    }
}

// ObjectInputFilter reports -1 when the current object is not an array.
pub(super) fn allow_input(record: &[u8]) -> bool {
    let (words, tail) = record.as_chunks::<8>();
    let [depth, refs, length, bytes] = words else {
        return false;
    };
    tail.is_empty()
        && (0..=12).contains(&i64::from_be_bytes(*depth))
        && (0..=4096).contains(&i64::from_be_bytes(*refs))
        && (-1..=4096).contains(&i64::from_be_bytes(*length))
        && (0..=1_048_576).contains(&i64::from_be_bytes(*bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admission_and_rounds() {
        let mut peers = Peers::default();
        assert_eq!(peers.begin_round(false), 0);
        assert_eq!(peers.begin_round(true), 1000);
        for i in 1..=32 {
            assert_eq!(peers.accept(), i);
        }
        assert_eq!(peers.accept(), 0);
        assert_eq!(peers.begin_round(false), 20);
        peers.disconnect(17).unwrap();
        assert_eq!(peers.accept(), 17);
        for i in (1..=32).rev().filter(|&i| i != 17) {
            assert_eq!(peers.next(), i);
        }
        assert_eq!(peers.next(), 0);
        assert_eq!(peers.disconnect(0), None);
        assert_eq!(peers.disconnect(33), None);
    }
    #[test]
    fn limits() {
        let check = |x: [i64; 4]| {
            allow_input(&x.into_iter().flat_map(i64::to_be_bytes).collect::<Vec<_>>())
        };
        let limits = [12, 4096, 4096, 1048576];
        assert!(check(limits));
        assert!(check([0, 0, -1, 0]));
        for i in 0..4 {
            let mut x = limits;
            x[i] += 1;
            assert!(!check(x));
        }
        assert!(!allow_input(&[]));
    }
}
