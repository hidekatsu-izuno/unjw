//! Whole-message delivery on top of the incremental RFC 6455 decoder.
//! Partial handlers consume Decoder output directly and never allocate here.
use super::Incoming::{self, *};

#[derive(Default)]
pub(in crate::runtime_cli) struct Whole {
    pending: Option<Incoming>,
    length: usize,
}

impl Whole {
    // None for a limit means forward that type immediately, including
    // fragments. Text units may be Java UTF-16 units or transport bytes.
    pub(in crate::runtime_cli) fn push(
        &mut self,
        chunk: Incoming,
        text: Option<usize>,
        binary: Option<usize>,
        utf16: bool,
    ) -> Result<Option<Incoming>, u16> {
        let (amount, last, limit) = match (&chunk, text, binary) {
            (Text(value, last), Some(limit), _) => (
                if utf16 {
                    value.encode_utf16().count()
                } else {
                    value.len()
                },
                *last,
                limit,
            ),
            (Binary(value, last), _, Some(limit)) => (value.len(), *last, limit),
            (Close(..), _, _) => {
                *self = Self::default();
                return Ok(Some(chunk));
            }
            _ => return Ok(Some(chunk)),
        };
        if self.length > limit || amount > limit - self.length {
            *self = Self::default();
            return Err(1009);
        }
        // The usual single-frame message keeps the decoder's allocation.
        if last && self.pending.is_none() {
            return Ok(Some(chunk));
        }
        self.length += amount;
        match (&mut self.pending, chunk) {
            (Some(Text(data, end)), Text(value, _)) => {
                data.push_str(&value);
                *end = last;
            }
            (Some(Binary(data, end)), Binary(value, _)) => {
                data.extend(value);
                *end = last;
            }
            (slot @ None, value) => *slot = Some(value),
            _ => {
                *self = Self::default();
                return Err(1002);
            }
        }
        if !last {
            return Ok(None);
        }
        self.length = 0;
        Ok(self.pending.take())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn masked_utf8_fragments_with_control_frame() {
        use super::super::{CONTINUATION, Decoder, PING, TEXT, write_frame};
        let mut frames = Vec::new();
        let mixed = "a🌊".as_bytes();
        for (opcode, last, bytes) in [
            (TEXT, false, &mixed[..3]),
            (PING, true, &b"ping"[..]),
            (CONTINUATION, true, &mixed[3..]),
        ] {
            write_frame(&mut frames, opcode, last, &mut bytes.to_vec(), true)
                .await
                .unwrap();
        }
        let mut reader = frames.as_slice();
        let mut decoder = Decoder::server();
        let mut whole = Whole::default();
        let mut events = Vec::new();
        while let Some(part) = decoder.next(&mut reader).await.unwrap() {
            if let Some(event) = whole.push(part, Some(3), Some(3), true).unwrap() {
                events.push(event);
            }
        }
        assert!(
            matches!(events.as_slice(),[Ping(v),Text(t,true)] if v.as_slice()==b"ping" && t=="a🌊")
        );
    }

    #[tokio::test]
    async fn large_frame_split_by_decoder_obeys_whole_limit() {
        use super::super::{BINARY, Decoder, RECEIVE_CHUNK, write_frame};
        let limit = RECEIVE_CHUNK as usize;
        let mut frames = Vec::new();
        write_frame(&mut frames, BINARY, true, &mut vec![23; limit + 1], true)
            .await
            .unwrap();
        let mut reader = frames.as_slice();
        let mut decoder = Decoder::server();
        let mut whole = Whole::default();
        let first = decoder.next(&mut reader).await.unwrap().unwrap();
        assert!(matches!(
            whole.push(first, None, Some(limit), false),
            Ok(None)
        ));
        let last = decoder.next(&mut reader).await.unwrap().unwrap();
        assert!(matches!(
            whole.push(last, None, Some(limit), false),
            Err(1009)
        ));
        assert!(whole.pending.is_none());
    }

    #[test]
    fn ping_does_not_end_fragmented_text() {
        let mut messages = Whole::default();
        let mut send = |part| messages.push(part, Some(3), Some(2), true);
        assert!(matches!(send(Text("🌊".into(), false)), Ok(None)));
        assert!(matches!(send(Ping(vec![1])),Ok(Some(Ping(v))) if v==[1]));
        assert!(matches!(send(Text("a".into(),true)),Ok(Some(Text(v,true))) if v=="🌊a"));
        assert!(matches!(send(Text("ab".into(), false)), Ok(None)));
        assert!(matches!(send(Text("🌊".into(), true)), Err(1009)));
    }
    #[test]
    fn binary_limits_and_close_reset() {
        let mut messages = Whole::default();
        let mut send = |part| messages.push(part, Some(3), Some(2), false);
        assert!(matches!(send(Binary(vec![1], false)), Ok(None)));
        assert!(matches!(send(Binary(vec![2],true)),Ok(Some(Binary(v,true))) if v==[1,2]));
        assert!(matches!(send(Binary(vec![0; 3], true)), Err(1009)));
        assert!(matches!(send(Text("🌊".into(), true)), Err(1009)));
        assert!(matches!(send(Text("old".into(), false)), Ok(None)));
        assert!(matches!(
            send(Close(1000, String::new())),
            Ok(Some(Close(1000, _)))
        ));
        assert!(matches!(send(Text(String::new(),true)),Ok(Some(Text(v,true))) if v.is_empty()));
    }
}
