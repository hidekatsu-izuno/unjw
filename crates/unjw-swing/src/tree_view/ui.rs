//! Rows are clipped vertically as the disclosure icon can extend left of a cell.
pub mod keys;
pub mod legs;
pub mod mouse;
pub mod repost;
pub mod search;
pub mod transfer;
use crate::Rectangle;
pub trait Rows {
    type Error;
    fn bounds(&mut self, row: i32) -> Result<Option<Rectangle>, Self::Error>;
    fn draw(&mut self, row: i32) -> Result<(), Self::Error>;
}
pub fn traverse<R: Rows>(
    rows: &mut R,
    count: i32,
    painting: bool,
    clip: Option<Rectangle>,
) -> Result<(i32, i32), R::Error> {
    let mut width = 0;
    let mut height = 0;
    for i in 0..count {
        let Some(r) = rows.bounds(i)? else { continue };
        let bottom = r.y.saturating_add(r.height);
        width = width.max(r.x.saturating_add(r.width));
        height = height.max(bottom);
        if !painting {
            continue;
        }
        if let Some(ref clip) = clip {
            if r.y >= clip.y.saturating_add(clip.height) {
                break;
            }
            if bottom <= clip.y {
                continue;
            }
        }
        rows.draw(i)?;
    }
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Trace(Vec<i32>);
    impl Rows for Trace {
        type Error = ();
        fn bounds(&mut self, i: i32) -> Result<Option<Rectangle>, ()> {
            Ok(Some(Rectangle::new(10 * i, 16 * i, 25, 16)))
        }
        fn draw(&mut self, i: i32) -> Result<(), ()> {
            self.0.push(i);
            Ok(())
        }
    }

    #[test]
    fn preferred_size_and_vertical_clip() {
        let mut trace = Trace(vec![]);
        assert_eq!(traverse(&mut trace, 4, false, None), Ok((55, 64)));
        assert!(trace.0.is_empty());
        let clip = Rectangle::new(0, 16, 1, 32);
        traverse(&mut trace, 4, true, Some(clip)).unwrap();
        assert_eq!(trace.0, [1, 2]);
    }
}
