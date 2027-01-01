//! Guest JFileChooser policy. Object handles stay opaque so subclasses of
//! File, FileSystemView and FileFilter retain control over all file queries.
pub mod actions;
pub trait Directory {
    type File: Copy;
    type Error;
    fn exists(&mut self, file: Self::File) -> Result<bool, Self::Error>;
    fn default_directory(&mut self) -> Result<Option<Self::File>, Self::Error>;
    fn equals(&mut self, file: Self::File, other: Option<Self::File>) -> Result<bool, Self::Error>;
    fn traversable(&mut self, file: Option<Self::File>) -> Result<bool, Self::Error>;
    fn parent(&mut self, file: Option<Self::File>) -> Result<Option<Self::File>, Self::Error>;
    fn identical(
        &mut self,
        a: Option<Self::File>,
        b: Option<Self::File>,
    ) -> Result<bool, Self::Error>;
    fn resolve(
        &mut self,
        old: Option<Self::File>,
        mut requested: Option<Self::File>,
    ) -> Result<Option<Self::File>, Self::Error> {
        if let Some(file) = requested
            && !self.exists(file)?
        {
            requested = old;
        }
        if requested.is_none() {
            requested = self.default_directory()?;
        }
        if let Some(current) = old
            && self.equals(current, requested)?
        {
            return Ok(old);
        }
        let mut previous = None;
        while !self.traversable(requested)? && !self.identical(previous, requested)? {
            previous = requested;
            requested = self.parent(requested)?;
        }
        Ok(requested)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Selection<T> {
    Unchanged,
    ClearSingle,
    Replace(Vec<T>),
}
pub fn filtered<T: Copy, E>(
    selected: Option<T>,
    multiple: bool,
    files: &[T],
    mut accept: impl FnMut(T) -> Result<bool, E>,
) -> Result<Selection<T>, E> {
    if multiple && !files.is_empty() {
        let mut keep = Vec::with_capacity(files.len());
        for &file in files {
            if accept(file)? {
                keep.push(file);
            }
        }
        if keep.len() != files.len() {
            return Ok(Selection::Replace(keep));
        }
    } else if let Some(file) = selected
        && !accept(file)?
    {
        return Ok(Selection::ClearSingle);
    }
    Ok(Selection::Unchanged)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_keeps_order_and_does_not_reselect_if_every_file_passes() {
        assert_eq!(
            filtered(Some(5), true, &[5, 2, 6, 4], |i| Ok::<_, ()>(i % 2 == 0)).unwrap(),
            Selection::Replace(vec![2, 6, 4])
        );
        assert_eq!(
            filtered(Some(5), true, &[5, 2], |_| Ok::<_, ()>(true)).unwrap(),
            Selection::Unchanged
        );
        assert_eq!(
            filtered(Some(5), false, &[2], |i| Ok::<_, ()>(i == 2)).unwrap(),
            Selection::ClearSingle
        );
    }
    struct Tree;
    impl Directory for Tree {
        type File = i32;
        type Error = ();
        fn exists(&mut self, i: i32) -> Result<bool, ()> {
            Ok(i >= 0)
        }
        fn default_directory(&mut self) -> Result<Option<i32>, ()> {
            Ok(Some(2))
        }
        fn equals(&mut self, i: i32, j: Option<i32>) -> Result<bool, ()> {
            Ok(Some(i) == j)
        }
        fn traversable(&mut self, i: Option<i32>) -> Result<bool, ()> {
            Ok(i == Some(2))
        }
        fn parent(&mut self, i: Option<i32>) -> Result<Option<i32>, ()> {
            Ok(i.map(|x| x / 2))
        }
        fn identical(&mut self, i: Option<i32>, j: Option<i32>) -> Result<bool, ()> {
            Ok(i == j)
        }
    }
    #[test]
    fn resolve_ascends_or_stops_on_a_self_parent() {
        assert_eq!(Tree.resolve(Some(5), Some(-1)), Ok(Some(5)));
        assert_eq!(Tree.resolve(None, None), Ok(Some(2)));
        assert_eq!(Tree.resolve(None, Some(11)), Ok(Some(2)));
        assert_eq!(Tree.resolve(None, Some(0)), Ok(Some(0)));
    }
}
