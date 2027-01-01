pub type Header = (i32, i32, i32, i32, i32);
pub fn header(d: &[u8]) -> Option<Header> {
    if d.get(..4)? != b"MThd" {
        return None;
    }
    let size = u32::from_be_bytes(d.get(4..8)?.try_into().ok()?);
    if size < 6 {
        return None;
    }
    let d = d.get(8..14)?;
    let format = u16::from_be_bytes([d[0], d[1]]);
    let count = u16::from_be_bytes([d[2], d[3]]);
    let raw = u16::from_be_bytes([d[4], d[5]]);
    let (division, resolution) = if raw & 0x8000 == 0 {
        (0f32, raw)
    } else {
        let fps = match d[4] as i8 {
            -24 => 24.,
            -25 => 25.,
            -29 => 29.97,
            -30 => 30.,
            _ => return None,
        };
        (fps, u16::from(d[5]))
    };
    Some((
        format.into(),
        division.to_bits() as i32,
        resolution.into(),
        count.into(),
        i32::try_from(size).ok()?.checked_add(8)?,
    ))
}
pub fn track(d: &[u8], mut i: usize) -> Option<(i32, i32)> {
    loop {
        let chunk = d.get(i..i + 8)?;
        let size = u32::from_be_bytes(chunk[4..].try_into().ok()?) as usize;
        i += 8;
        let end = i.checked_add(size)?;
        if end > d.len() {
            return None;
        }
        if &chunk[..4] == b"MTrk" {
            return Some((i as i32, end as i32));
        }
        i = end;
    }
}
fn vlq(d: &[u8], pos: &mut usize) -> Option<usize> {
    let mut n = 0;
    for _ in 0..4 {
        let byte = *d.get(*pos)?;
        *pos += 1;
        n = (n << 7) | usize::from(byte & 127);
        if byte < 128 {
            return Some(n);
        }
    }
    None
}
pub type Packet = (i32, i32, i32, i32, Vec<u8>);
pub fn packet(d: &[u8], previous: u8) -> Option<Packet> {
    let mut i = 0;
    let delta = vlq(d, &mut i)?;
    let mut status = *d.get(i)?;
    if status < 128 {
        if !(0x80..=0xef).contains(&previous) {
            return None;
        }
        status = previous;
    } else {
        i += 1;
    }
    let mut msg = vec![status];
    let mut payload = 0;
    match status {
        0x80..=0xef => {
            let end = i + if (0xc0..=0xdf).contains(&status) {
                1
            } else {
                2
            };
            let bytes = d.get(i..end)?;
            if bytes.iter().any(|x| *x > 127) {
                return None;
            }
            msg.extend_from_slice(bytes);
            i = end;
        }
        0xf0 | 0xf7 | 0xff => {
            let start = i;
            if status == 0xff {
                i += 1;
            }
            payload = vlq(d, &mut i)?;
            let data = if status == 0xff { start } else { i };
            i += payload;
            msg.extend_from_slice(d.get(data..i)?);
        }
        _ => return None,
    }
    Some((i as i32, delta as i32, status as i32, payload as i32, msg))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smpte_and_chunk_bounds() {
        let mut file = b"MThd\x00\x00\x00\x06\x00\x01\x00\x01\xe3\x28".to_vec();
        assert_eq!(
            header(&file),
            Some((1, 29.97f32.to_bits() as i32, 40, 1, 14))
        );
        file.extend_from_slice(b"info\x00\x00\x00\x01xMTrk\x00\x00\x00\x04\x00\xff\x2f\x00");
        assert_eq!(track(&file, 14), Some((31, 35)));
        file.pop();
        assert!(track(&file, 14).is_none());
        file[12] = 0xe4;
        assert!(header(&file).is_none());
    }

    #[test]
    fn running_status_and_bounded_packets() {
        assert_eq!(
            packet(&[0x81, 0, 64, 99], 0x90),
            Some((4, 128, 144, 0, vec![144, 64, 99]))
        );
        assert!(packet(&[0, 64, 99], 0).is_none());
        assert!(packet(&[0, 0xff, 1, 3, 0, 0], 0).is_none());
        assert!(packet(&[0x80; 8], 0).is_none());
        assert_eq!(
            packet(&[0, 0xf0, 2, 17, 0xf7], 0).unwrap().4,
            [0xf0, 17, 0xf7]
        );
        assert_eq!(packet(&[0, 0xff, 47, 0], 0).unwrap().4, [0xff, 47, 0]);
    }
}
