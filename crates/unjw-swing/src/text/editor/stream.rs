//! Preserve the boundaries at which DefaultEditorKit notifies document filters.
//! A trailing CR is held until the next Reader result, even across short reads.
use super::LineEnding;
#[derive(Default)]
pub struct ReaderState {
    pending_cr: bool,
    pub ending: LineEnding,
}
impl ReaderState {
    pub fn push<E>(
        &mut self,
        buf: &mut [u16],
        mut insert: impl FnMut(&[u16]) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut start = 0;
        for i in 0..buf.len() {
            if self.pending_cr {
                if buf[i] == 10 {
                    if i > start + 1 {
                        insert(&buf[start..i - 1])?;
                    }
                    self.ending = LineEnding::CrLf;
                    start = i;
                } else {
                    if self.ending == LineEnding::Lf {
                        self.ending = LineEnding::Cr;
                    }
                    if i == 0 {
                        insert(&[10])?;
                    } else {
                        buf[i - 1] = 10;
                    }
                }
            }
            self.pending_cr = buf[i] == 13;
        }
        let end = buf.len().saturating_sub(self.pending_cr as usize);
        if start < end {
            insert(&buf[start..end])?;
        }
        Ok(())
    }
    pub fn finish<E>(
        mut self,
        mut insert: impl FnMut(&[u16]) -> Result<(), E>,
    ) -> Result<LineEnding, E> {
        if self.pending_cr {
            insert(&[10])?;
            if self.ending == LineEnding::Lf {
                self.ending = LineEnding::Cr;
            }
        }
        Ok(self.ending)
    }
}
#[test]
fn short_reads_preserve_crlf_and_utf16() {
    let input: Vec<_> = "a\r\rb\r\n😀\rc\n\r".encode_utf16().collect();
    let expected = super::DefaultEditorKit::normalize(&input);
    for n in 1..=input.len() {
        let mut state = ReaderState::default();
        let mut data = input.clone();
        let mut result = vec![];
        let mut append = |s: &[u16]| {
            result.extend_from_slice(s);
            Ok::<_, ()>(())
        };
        for buf in data.chunks_mut(n) {
            state.push(buf, &mut append).unwrap();
        }
        let end = state.finish(append).unwrap();
        assert_eq!((result, end), expected);
    }
}
