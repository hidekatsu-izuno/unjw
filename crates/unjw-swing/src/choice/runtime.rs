//! Operations on application-provided list data and selection models.
pub trait ListRuntime {
    type Object: Copy;
    type Error;
    fn at(&mut self, index: i32) -> Result<Option<Self::Object>, Self::Error>;
    fn equals(
        &mut self,
        value: Self::Object,
        item: Option<Self::Object>,
    ) -> Result<bool, Self::Error>;
    fn starts_with(
        &mut self,
        value: Self::Object,
        prefix: Self::Object,
    ) -> Result<bool, Self::Error>;
    fn select(&mut self, index: i32) -> Result<(), Self::Error>;
    fn append(&mut self, item: Option<Self::Object>) -> Result<(), Self::Error>;

    fn select_indices(
        &mut self,
        len: i32,
        indices: impl IntoIterator<Item = i32>,
    ) -> Result<(), Self::Error> {
        for i in indices {
            if i < len {
                self.select(i)?;
            }
        }
        Ok(())
    }
    fn collect_selected(
        &mut self,
        len: i32,
        indices: impl IntoIterator<Item = i32>,
    ) -> Result<(), Self::Error> {
        for i in indices {
            if i >= len {
                break;
            }
            let item = self.at(i)?;
            self.append(item)?;
        }
        Ok(())
    }
    fn find_value(&mut self, len: i32, value: Self::Object) -> Result<i32, Self::Error> {
        for i in 0..len {
            let item = self.at(i)?;
            if self.equals(value, item)? {
                return Ok(i);
            }
        }
        Ok(-1)
    }
    fn next_match(
        &mut self,
        len: i32,
        prefix: Self::Object,
        start: i32,
        forward: bool,
    ) -> Result<i32, Self::Error> {
        if !(0..len).contains(&start) {
            return Ok(-1);
        }
        let mut i = start;
        loop {
            if let Some(item) = self.at(i)?
                && self.starts_with(item, prefix)?
            {
                return Ok(i);
            }
            i = if forward {
                if i + 1 == len { 0 } else { i + 1 }
            } else if i == 0 {
                len - 1
            } else {
                i - 1
            };
            if i == start {
                return Ok(-1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct List {
        values: Vec<Option<&'static str>>,
        selected: Vec<i32>,
        output: Vec<Option<&'static str>>,
    }
    impl ListRuntime for List {
        type Object = &'static str;
        type Error = ();
        fn at(&mut self, i: i32) -> Result<Option<Self::Object>, ()> {
            Ok(self.values[i as usize])
        }
        fn equals(&mut self, a: Self::Object, b: Option<Self::Object>) -> Result<bool, ()> {
            Ok(Some(a) == b)
        }
        fn starts_with(&mut self, a: Self::Object, b: Self::Object) -> Result<bool, ()> {
            Ok(a.to_uppercase().starts_with(b))
        }
        fn select(&mut self, i: i32) -> Result<(), ()> {
            self.selected.push(i);
            Ok(())
        }
        fn append(&mut self, v: Option<Self::Object>) -> Result<(), ()> {
            self.output.push(v);
            Ok(())
        }
    }
    #[test]
    fn search_wraps_in_both_directions_and_skips_nulls() {
        let mut m = List {
            values: vec![Some("alpha"), None, Some("amber"), Some("ash")],
            selected: vec![],
            output: vec![],
        };
        assert_eq!(m.next_match(4, "A", 1, true), Ok(2));
        assert_eq!(m.next_match(4, "A", 1, false), Ok(0));
        assert_eq!(m.next_match(4, "ASH", 0, false), Ok(3));
        assert_eq!(m.next_match(4, "AL", 3, true), Ok(0));
        assert_eq!(m.find_value(4, "ash"), Ok(3));
        assert_eq!(m.next_match(4, "Z", 1, false), Ok(-1));
        m.select_indices(4, [2, 4, 1, 7]).unwrap();
        assert_eq!(m.selected, [2, 1]);
        m.collect_selected(4, [1, 2, 6]).unwrap();
        assert_eq!(m.output, [None, Some("amber")]);
    }
}
