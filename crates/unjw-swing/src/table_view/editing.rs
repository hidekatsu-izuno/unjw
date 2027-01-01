//! JTable editor lifecycle. Editors can call back into the table while a
//! stop, cancel or listener notification is still in progress.
pub trait Start {
    type Handle: Copy;
    type Error;
    fn current(&mut self) -> Result<Option<Self::Handle>, Self::Error>;
    fn stop(&mut self, editor: Self::Handle) -> Result<bool, Self::Error>;
    fn rows(&mut self) -> Result<i32, Self::Error>;
    fn columns(&mut self) -> Result<i32, Self::Error>;
    fn hit(&mut self, row: i32, column: i32) -> Result<bool, Self::Error>;
    fn editable(&mut self, row: i32, column: i32) -> Result<bool, Self::Error>;
    fn editor(&mut self, row: i32, column: i32) -> Result<Option<Self::Handle>, Self::Error>;
    fn accepts(&mut self, editor: Self::Handle) -> Result<bool, Self::Error>;
    fn prepare(
        &mut self,
        editor: Self::Handle,
        row: i32,
        column: i32,
    ) -> Result<Option<Self::Handle>, Self::Error>;
    fn remove(&mut self) -> Result<(), Self::Error>;
    fn install(
        &mut self,
        editor: Self::Handle,
        component: Self::Handle,
        row: i32,
        column: i32,
    ) -> Result<(), Self::Error>;
    fn listen(&mut self, editor: Self::Handle) -> Result<(), Self::Error>;

    fn edit(&mut self, row: i32, column: i32) -> Result<bool, Self::Error> {
        // Even an out-of-range request first asks the existing editor to commit.
        if let Some(current) = self.current()?
            && !self.stop(current)?
        {
            return Ok(false);
        }
        if row < 0
            || row >= self.rows()?
            || column < 0
            || column >= self.columns()?
            || !self.hit(row, column)?
            || !self.editable(row, column)?
        {
            return Ok(false);
        }
        let Some(editor) = self.editor(row, column)? else {
            return Ok(false);
        };
        if !self.accepts(editor)? {
            return Ok(false);
        }
        let Some(component) = self.prepare(editor, row, column)? else {
            self.remove()?;
            return Ok(false);
        };
        self.install(editor, component, row, column)?;
        self.listen(editor)?;
        Ok(true)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndEdit {
    Commit,
    Remove,
    StopOrCancel,
    ForceCancel,
}
impl EndEdit {
    pub const ALL: [Self; 4] = [
        Self::Commit,
        Self::Remove,
        Self::StopOrCancel,
        Self::ForceCancel,
    ];
}
pub trait Finish {
    type Handle: Copy;
    type Error;
    fn editor(&mut self) -> Result<Option<Self::Handle>, Self::Error>;
    fn value(&mut self, editor: Self::Handle) -> Result<Option<Self::Handle>, Self::Error>;
    fn row(&mut self) -> Result<i32, Self::Error>;
    fn column(&mut self) -> Result<i32, Self::Error>;
    fn write(
        &mut self,
        value: Option<Self::Handle>,
        row: i32,
        column: i32,
    ) -> Result<(), Self::Error>;
    fn remove(&mut self) -> Result<(), Self::Error>;
    fn stop(&mut self, editor: Self::Handle) -> Result<bool, Self::Error>;
    fn cancel(&mut self, editor: Self::Handle) -> Result<(), Self::Error>;
    fn unlisten(&mut self, editor: Self::Handle) -> Result<(), Self::Error>;
    fn detach(&mut self) -> Result<(), Self::Error>;

    fn finish(&mut self, action: EndEdit) -> Result<(), Self::Error> {
        let Some(editor) = self.editor()? else {
            return Ok(());
        };
        match action {
            EndEdit::Commit => {
                let value = self.value(editor)?;
                let row = self.row()?;
                let column = self.column()?;
                self.write(value, row, column)?;
                self.remove()
            }
            EndEdit::Remove => {
                self.unlisten(editor)?;
                self.detach()
            }
            EndEdit::StopOrCancel => {
                if !self.stop(editor)?
                    && let Some(active) = self.editor()?
                {
                    self.cancel(active)?;
                }
                Ok(())
            }
            EndEdit::ForceCancel => {
                self.cancel(editor)?;
                if self.editor()?.is_some() {
                    self.remove()?;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Session {
        editor: Option<i32>,
        trace: Vec<&'static str>,
    }
    impl Finish for Session {
        type Handle = i32;
        type Error = ();
        fn editor(&mut self) -> Result<Option<i32>, ()> {
            Ok(self.editor)
        }
        fn value(&mut self, _: i32) -> Result<Option<i32>, ()> {
            Ok(Some(9))
        }
        fn row(&mut self) -> Result<i32, ()> {
            Ok(2)
        }
        fn column(&mut self) -> Result<i32, ()> {
            Ok(4)
        }
        fn write(&mut self, v: Option<i32>, r: i32, c: i32) -> Result<(), ()> {
            assert_eq!((v, r, c), (Some(9), 2, 4));
            self.trace.push("write");
            Ok(())
        }
        fn remove(&mut self) -> Result<(), ()> {
            self.finish(EndEdit::Remove)
        }
        fn unlisten(&mut self, _: i32) -> Result<(), ()> {
            self.trace.push("unlisten");
            Ok(())
        }
        fn detach(&mut self) -> Result<(), ()> {
            self.trace.push("detach");
            self.editor = None;
            Ok(())
        }
        fn stop(&mut self, _: i32) -> Result<bool, ()> {
            self.trace.push("stop");
            Ok(false)
        }
        fn cancel(&mut self, _: i32) -> Result<(), ()> {
            self.trace.push("cancel");
            Ok(())
        }
    }
    #[test]
    fn commit_writes_before_detach_and_ignores_stale_notifications() {
        let mut s = Session {
            editor: Some(1),
            ..Default::default()
        };
        s.finish(EndEdit::Commit).unwrap();
        s.finish(EndEdit::Commit).unwrap();
        assert_eq!(s.trace, ["write", "unlisten", "detach"]);
    }
    #[test]
    fn force_cancel_removes_editor_even_if_it_does_not_emit_a_cancel_event() {
        let mut s = Session {
            editor: Some(1),
            ..Default::default()
        };
        s.finish(EndEdit::ForceCancel).unwrap();
        assert_eq!(s.trace, ["cancel", "unlisten", "detach"]);
    }
}

/// View coordinates before subtracting the spacing between cells.
pub struct CellBounds {
    pub column: i32,
    pub columns: i32,
    pub table_width: i32,
    pub left: i32,
    pub right: i32,
    pub left_to_right: bool,
    pub y: i32,
    pub height: i32,
    pub valid_row: bool,
    pub row_margin: i32,
    pub column_margin: i32,
}
impl CellBounds {
    pub fn rect<E>(
        &self,
        spacing: bool,
        mut width: impl FnMut(i32) -> Result<i32, E>,
    ) -> Result<(i32, i32, i32, i32), E> {
        let mut y = self.y;
        let mut h = self.height;
        let valid_col = (0..self.columns).contains(&self.column);
        let (mut x, mut w) = if valid_col {
            let mut offset = 0i32;
            for col in 0..self.column {
                offset = offset.wrapping_add(width(col)?);
            }
            let w = width(self.column)?;
            let x = if self.left_to_right {
                self.left.wrapping_add(offset)
            } else {
                self.table_width
                    .wrapping_sub(self.right)
                    .wrapping_sub(offset)
                    .wrapping_sub(w)
            };
            (x, w)
        } else {
            (
                if self.left_to_right == (self.column >= 0) {
                    self.table_width
                } else {
                    0
                },
                0,
            )
        };
        if self.valid_row && valid_col && !spacing {
            let dx = self.column_margin.min(w);
            let dy = self.row_margin.min(h);
            x = x.wrapping_add(dx / 2);
            y = y.wrapping_add(dy / 2);
            w = w.wrapping_sub(dx);
            h = h.wrapping_sub(dy);
        }
        Ok((x, y, w, h))
    }
}

/// Conversion performed by JTable.GenericEditor and NumberEditor on stop.
#[derive(Debug, PartialEq)]
pub enum Value {
    Empty,
    Text,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
}
pub const NUMBER_TYPES: [(&str, &str); 6] = [
    ("java/lang/Byte", "(B)Ljava/lang/Byte;"),
    ("java/lang/Short", "(S)Ljava/lang/Short;"),
    ("java/lang/Integer", "(I)Ljava/lang/Integer;"),
    ("java/lang/Long", "(J)Ljava/lang/Long;"),
    ("java/lang/Float", "(F)Ljava/lang/Float;"),
    ("java/lang/Double", "(D)Ljava/lang/Double;"),
];
pub fn convert(kind: i32, units: &[u16]) -> Option<Value> {
    if kind == 0 {
        return Some(Value::Text);
    }
    if units.is_empty() {
        return Some(Value::Empty);
    }
    let text = String::from_utf16(units).ok()?;
    let decimal = text.trim_matches(|ch| ch <= ' ');
    let decimal = decimal
        .strip_suffix(['f', 'F', 'd', 'D'])
        .unwrap_or(decimal);
    Some(match kind {
        1 => Value::Byte(text.parse().ok()?),
        2 => Value::Short(text.parse().ok()?),
        3 => Value::Int(text.parse().ok()?),
        4 => Value::Long(text.parse().ok()?),
        5 => Value::Float(decimal.parse().ok()?),
        6 => Value::Double(decimal.parse().ok()?),
        _ => return None,
    })
}
