//! Parent column maxima determine the space reserved for each item. The
//! original widths are restored after aligning content in those columns.
pub const LEN: usize = 42;
const ICON: usize = 0;
const TEXT: usize = 1;
const ACC: usize = 2;
const CHECK: usize = 3;
const ARROW: usize = 4;
const LABEL: usize = 5;
#[derive(Default, Copy, Clone)]
struct Rect {
    x: i64,
    y: i64,
    w: i64,
    h: i64,
}
pub fn arrange(input: &[i32; LEN]) -> [i32; 24] {
    let d = input.map(i64::from);
    let (x, y, w, h) = (d[24], d[25], d[26], d[27]);
    let (gap, leading, after, min, vert) = (d[28], d[29], d[30], d[31], d[32]);
    let (ltr, column, top, check) = (d[33] != 0, d[34] != 0, d[35] != 0, d[36] != 0);
    let mut r = [Rect::default(); 6];
    for (i, b) in r.iter_mut().enumerate() {
        b.w = if (column && matches!(i, ICON | TEXT)) || (!column && i == LABEL) {
            d[i * 4 + 3]
        } else {
            d[i * 4]
        };
        b.h = d[i * 4 + 1];
    }
    let leading_items: &[usize] = if column {
        &[CHECK, ICON, TEXT]
    } else {
        &[CHECK, LABEL]
    };
    for (items, from_left) in [(leading_items, ltr), (&[ARROW, ACC][..], !ltr)] {
        let mut offset = leading;
        for &i in items {
            if !top && matches!(i, TEXT | LABEL) {
                offset = offset.max(min);
            }
            r[i].x = if from_left {
                x + offset
            } else {
                x + w - offset - r[i].w
            };
            if r[i].w > 0 {
                offset += r[i].w + if i == CHECK { after } else { gap };
            }
        }
    }
    for (i, b) in r[..LABEL].iter_mut().enumerate() {
        let orig = d[i * 4 + 2];
        if d[37 + i] == 4 {
            b.x += b.w - orig;
        }
        b.w = orig;
    }
    let center = 2 * y
        + match vert {
            1 => r[LABEL].h,
            3 => 2 * h - r[LABEL].h,
            _ => h,
        };
    if column {
        for i in [ICON, TEXT] {
            r[i].y = (center - r[i].h) / 2;
        }
        let (a, b) = (r[ICON], r[TEXT]);
        let left = a.x.min(b.x);
        let top = a.y.min(b.y);
        r[LABEL] = Rect {
            x: left,
            y: top,
            w: (a.x + a.w).max(b.x + b.w) - left,
            h: (a.y + a.h).max(b.y + b.h) - top,
        };
    } else {
        r[LABEL].y = (center - r[LABEL].h) / 2;
    }
    let mut align = |i: usize, place: bool| {
        if place {
            r[i].y = (2 * r[LABEL].y + r[LABEL].h - r[i].h) / 2;
        }
        let dy = if r[i].y < y {
            y - r[i].y
        } else {
            (y + h - r[i].y - r[i].h).min(0)
        };
        for b in &mut r {
            b.y += dy;
        }
    };
    align(ACC, true);
    if check {
        align(ARROW, true);
        align(CHECK, true);
    }
    let mut result = [0; 24];
    for (out, b) in result.chunks_exact_mut(4).zip(r) {
        out.copy_from_slice(&[b.x as i32, b.y as i32, b.w as i32, b.h as i32]);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirrored_columns_keep_original_width() {
        let mut d = [0; LEN];
        d[..24].copy_from_slice(&[
            9, 10, 9, 16, 21, 12, 21, 30, 20, 11, 16, 20, 10, 8, 7, 10, 12, 12, 10, 12, 33, 12, 0,
            0,
        ]);
        d[24..37].copy_from_slice(&[2, 3, 160, 28, 4, 3, 5, 44, 0, 1, 1, 0, 1]);
        d[37..].fill(2);
        let left = arrange(&d);
        assert_eq!(&left[0..4], &[20, 12, 9, 10]);
        assert_eq!(&left[4..8], &[46, 11, 21, 12]);
        assert_eq!(&left[8..12], &[123, 11, 16, 11]);
        d[33] = 0;
        d[37..].fill(4);
        let right = arrange(&d);
        for (a, b) in left.chunks_exact(4).zip(right.chunks_exact(4)) {
            assert_eq!(a[0] + b[0] + a[2], 164);
            assert_eq!(a[1..], b[1..]);
        }
    }
}
