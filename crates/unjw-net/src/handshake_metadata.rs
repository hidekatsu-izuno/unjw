//! Observe the TLS 1.2 ECDHE signature identifier for JSSE policy.
//! The OS handles authentication. Keep at most the named curve, public
//! point and signature scheme from ServerKeyExchange, even for fragmented
//! handshake messages. Never inspect encrypted records.
#[derive(Default)]
pub(crate) struct Metadata {
    header: [u8; 4],
    used: usize,
    remaining: usize,
    prefix: Vec<u8>,
    stopped: bool,
}
impl Metadata {
    pub(crate) fn record(&mut self, record: &[u8]) {
        if self.stopped {
            return;
        }
        let [22, _, _, hi, lo, mut_body @ ..] = record else {
            self.stopped = true;
            return;
        };
        if usize::from(u16::from_be_bytes([*hi, *lo])) != mut_body.len() {
            self.stopped = true;
            return;
        }
        let mut body = mut_body;
        while !body.is_empty() {
            if self.used < 4 {
                let n = (4 - self.used).min(body.len());
                self.header[self.used..self.used + n].copy_from_slice(&body[..n]);
                self.used += n;
                body = &body[n..];
                if self.used < 4 {
                    return;
                }
                let [_, a, b, c] = self.header;
                self.remaining = u32::from_be_bytes([0, a, b, c]) as usize;
            }
            let n = body.len().min(self.remaining);
            if self.header[0] == 12 {
                let keep = n.min(261 - self.prefix.len());
                self.prefix.extend_from_slice(&body[..keep]);
            }
            body = &body[n..];
            self.remaining -= n;
            if self.remaining == 0 {
                self.used = 0;
                if self.header[0] == 12 {
                    self.stopped = true;
                    return;
                }
            }
        }
    }
    pub(crate) fn signature(&self) -> Option<(u16, u16)> {
        if !self.stopped || self.remaining != 0 {
            return None;
        }
        let [3, hi, lo, n, rest @ ..] = self.prefix.as_slice() else {
            return None;
        };
        let (_, suffix) = rest.split_at_checked(usize::from(*n))?;
        let [hash, sig, ..] = suffix else { return None };
        Some((
            u16::from_be_bytes([*hi, *lo]),
            u16::from_be_bytes([*hash, *sig]),
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn feed(meta: &mut Metadata, body: &[u8]) {
        let mut record = vec![22, 3, 3, 0, body.len() as u8];
        record.extend_from_slice(body);
        meta.record(&record)
    }
    #[test]
    fn fragmented_messages() {
        let messages = [
            11, 0, 0, 2, 12, 1, 12, 0, 0, 10, 3, 0, 23, 1, 42, 4, 3, 0, 1, 99,
        ];
        for i in 0..=messages.len() {
            let mut meta = Metadata::default();
            feed(&mut meta, &messages[..i]);
            feed(&mut meta, &messages[i..]);
            assert_eq!(meta.signature(), Some((23, 0x0403)));
        }
    }
    #[test]
    fn incomplete_and_encrypted_messages() {
        let mut meta = Metadata::default();
        feed(&mut meta, &[12, 0, 0, 12, 3, 0, 23, 1, 42, 2, 1]);
        meta.record(&[20, 3, 3, 0, 1, 1]);
        feed(&mut meta, &[0; 5]);
        assert_eq!(meta.signature(), None)
    }
}
