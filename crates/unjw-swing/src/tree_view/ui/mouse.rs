//! BasicTreeUI mouse press and selection policy.
pub fn control(x: i32, left: i32, width: i32, indent: i32, icon: i32, rtl: i32) -> i32 {
    let [x, left, width, indent, icon] = [x, left, width, indent, icon].map(i64::from);
    let start = if rtl != 0 {
        left + width + indent - 1 - icon / 2
    } else {
        left - indent + 1 - (icon + 1) / 2
    };
    i32::from(x >= start && x < start + icon)
}
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum Query {
    Accept,
    Editing,
    StopFirst,
    X,
    Y,
    Bottom,
    Left,
    Right,
    Shift,
    Shortcut,
    Toggle,
    Selected,
    Single,
    Row,
    Button,
}
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum Send {
    Stop,
    Cancel,
    Focus,
    Control,
    Select,
    Toggle,
}
pub trait View {
    type Path: Copy;
    type Error;
    fn query(&mut self, p: Self::Path, q: Query) -> Result<i32, Self::Error>;
    fn send(&mut self, p: Self::Path, s: Send) -> Result<bool, Self::Error>;
    fn closest(&mut self, x: i32, y: i32) -> Result<Option<Self::Path>, Self::Error>;
    fn anchor(&mut self) -> Result<Option<Self::Path>, Self::Error>;
    fn set_anchor(&mut self, p: Self::Path) -> Result<(), Self::Error>;
    fn set_lead(&mut self, p: Self::Path) -> Result<(), Self::Error>;
    fn change(&mut self, p: Self::Path, how: Change) -> Result<(), Self::Error>;
    fn interval(&mut self, a: i32, b: i32, how: Change) -> Result<(), Self::Error>;
}
#[derive(Clone, Copy)]
pub enum Change {
    Set,
    Add,
    Remove,
}
pub fn perform<V: View>(v: &mut V, p: V::Path, selection: bool) -> Result<(), V::Error> {
    use Change::*;
    use Query::*;
    if !selection {
        if v.query(p, Accept)? == 0 {
            return Ok(());
        }
        if v.query(p, Editing)? != 0 {
            if v.query(p, StopFirst)? != 0 {
                if !v.send(p, Send::Stop)? {
                    return Ok(());
                }
            } else {
                v.send(p, Send::Cancel)?;
            }
        }
        let x = v.query(p, X)?;
        let y = v.query(p, Y)?;
        let path = v.closest(x, y)?;
        v.send(p, Send::Focus)?;
        if let Some(p) = path
            && y < v.query(p, Bottom)?
        {
            let left = v.query(p, Left)?;
            let right = v.query(p, Right)?;
            v.send(p, Send::Control)?;
            if x >= left && x < right {
                v.send(p, Send::Select)?;
            }
        }
    } else if v.query(p, Shift)? != 0 {
        let Some(a) = v.anchor()? else {
            return v.change(p, Set);
        };
        let anchor = v.query(a, Row)?;
        if anchor < 0 || v.query(p, Single)? != 0 {
            return v.change(p, Set);
        }
        let row = v.query(p, Row)?;
        if v.query(p, Shortcut)? != 0 {
            if v.query(a, Selected)? != 0 {
                v.interval(anchor, row, Add)?;
            } else {
                v.interval(anchor, row, Remove)?;
                v.interval(row, row, Add)?;
            }
        } else {
            v.interval(anchor.min(row), anchor.max(row), Set)?;
        }
        v.set_anchor(a)?;
        v.set_lead(p)?;
    } else if v.query(p, Shortcut)? != 0 {
        let how = if v.query(p, Selected)? != 0 {
            Remove
        } else {
            Add
        };
        v.change(p, how)?;
        v.set_anchor(p)?;
        v.set_lead(p)?;
    } else if v.query(p, Button)? != 0 {
        v.change(p, Set)?;
        if v.query(p, Toggle)? != 0 {
            v.send(p, Send::Toggle)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::control;

    #[test]
    fn odd_icon_is_centered_on_the_leading_edge() {
        assert_eq!(control(2, 20, 45, 13, 9, 0), 0);
        assert_eq!(control(3, 20, 45, 13, 9, 0), 1);
        assert_eq!(control(11, 20, 45, 13, 9, 0), 1);
        assert_eq!(control(12, 20, 45, 13, 9, 0), 0);
        assert_eq!(control(72, 20, 45, 13, 9, 1), 0);
        assert_eq!(control(73, 20, 45, 13, 9, 1), 1);
        assert_eq!(control(81, 20, 45, 13, 9, 1), 1);
        assert_eq!(control(82, 20, 45, 13, 9, 1), 0);
    }
}
