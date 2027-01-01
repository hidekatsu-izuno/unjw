//! Collect an uncommitted row so that a later break can discard the
//! portion following the best break opportunity without changing parents.
pub trait Source {
    type View: Copy;
    type Error;
    fn create(&mut self, position: i32, available: i32) -> Result<Option<Self::View>, Self::Error>;
    fn existing(&mut self, index: i32) -> Result<Option<Self::View>, Self::Error>;
    fn offset(&mut self, view: Self::View, end: bool) -> Result<i32, Self::Error>;
    fn weight(&mut self, view: Self::View, x: f32, left: f32) -> Result<i32, Self::Error>;
    fn width(&mut self, view: Self::View, x: f32) -> Result<f32, Self::Error>;
    fn split(
        &mut self,
        view: Self::View,
        pos: i32,
        x: f32,
        left: f32,
    ) -> Result<Option<Self::View>, Self::Error>;
    fn replace(&mut self, views: &[Self::View]) -> Result<(), Self::Error>;
}
pub fn row<S: Source>(
    host: &mut S,
    mut position: i32,
    end: i32,
    mut x: f32,
    mut left: f32,
) -> Result<i32, S::Error> {
    let adjust = position < 0;
    let mut pending = vec![];
    let mut best = None;
    let mut weight = 0;
    let mut overflow = false;
    while if adjust {
        pending.len() < (end as usize)
    } else {
        position < end && left >= 0.0
    } {
        let next = if adjust {
            host.existing(pending.len() as i32)?
        } else {
            host.create(position, left as i32)?
        };
        let Some(view) = next else {
            break;
        };
        let priority = host.weight(view, x, left)?;
        if priority > 0 && priority >= weight {
            weight = priority;
            best = Some((pending.len(), view, x, left));
            if priority >= 3000 {
                break;
            }
        }
        let span = host.width(view, x)?;
        if !adjust && span > left && best.is_some() {
            overflow = true;
            break;
        }
        pending.push(view);
        if !adjust {
            let after = host.offset(view, true)?;
            if after <= position {
                break;
            }
            position = after;
            if span > left {
                break;
            }
        }
        left -= span;
        x += span;
    }
    if let Some((index, view, start, space)) = best
        && (adjust || weight >= 3000 || overflow)
    {
        let offset = host.offset(view, false)?;
        let part = host.split(view, offset, start, space)?;
        pending.truncate(index);
        if let Some(part) = part {
            pending.push(part);
        } else if pending.is_empty() {
            pending.push(view);
        }
    } else if adjust {
        return Ok(position);
    }
    host.replace(&pending)?;
    if let Some(&last) = pending.last() {
        host.offset(last, true)
    } else {
        Ok(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;
    type Run = (i32, i32);
    struct Runs {
        weights: [i32; 3],
        row: Vec<Run>,
    }
    impl Source for Runs {
        type View = Run;
        type Error = Infallible;
        fn create(&mut self, p: i32, _: i32) -> Result<Option<Run>, Infallible> {
            Ok(Some((p, p + 3)))
        }
        fn existing(&mut self, i: i32) -> Result<Option<Run>, Infallible> {
            Ok(self.row.get(i as usize).copied())
        }
        fn offset(&mut self, v: Run, end: bool) -> Result<i32, Infallible> {
            Ok(if end { v.1 } else { v.0 })
        }
        fn weight(&mut self, v: Run, _: f32, _: f32) -> Result<i32, Infallible> {
            Ok(self.weights[v.0 as usize / 3])
        }
        fn width(&mut self, v: Run, _: f32) -> Result<f32, Infallible> {
            Ok((v.1 - v.0) as f32)
        }
        fn split(
            &mut self,
            v: Run,
            pos: i32,
            _: f32,
            left: f32,
        ) -> Result<Option<Run>, Infallible> {
            Ok(Some((pos, v.1.min(pos + left as i32))))
        }
        fn replace(&mut self, views: &[Run]) -> Result<(), Infallible> {
            self.row = views.to_vec();
            Ok(())
        }
    }
    #[test]
    fn best_break_discards_later_runs_and_ties_prefer_last() {
        let mut runs = Runs {
            weights: [2000, 1000, 0],
            row: vec![],
        };
        assert_eq!(row(&mut runs, 0, 9, 0., 7.), Ok(3));
        assert_eq!(runs.row, [(0, 3)]);
        runs.weights = [1000, 1000, 0];
        assert_eq!(row(&mut runs, 0, 9, 0., 7.), Ok(6));
        assert_eq!(runs.row, [(0, 3), (3, 6)]);
        assert_eq!(row(&mut runs, -1, 2, 0., 5.), Ok(5));
        assert_eq!(runs.row, [(0, 3), (3, 5)]);
    }
    #[test]
    fn unbreakable_run_can_overflow_and_forced_break_stops_early() {
        let mut runs = Runs {
            weights: [0, 3000, 0],
            row: vec![],
        };
        assert_eq!(row(&mut runs, 0, 9, 0., 1.), Ok(3));
        assert_eq!(row(&mut runs, 0, 9, 0., 10.), Ok(6));
    }
}
