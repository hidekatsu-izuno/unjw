//! JTree editing. An editor can synchronously fire a stopped/cancelled event
//! while a request is still in flight, or return without firing an event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Request {
    Start,
    Stop,
    Cancel,
    Stopped,
    Canceled,
    Complete,
}
impl Request {
    pub const ALL: [Self; 6] = [
        Self::Start,
        Self::Stop,
        Self::Cancel,
        Self::Stopped,
        Self::Canceled,
        Self::Complete,
    ];
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Finish {
    Discard,
    Commit,
    Cancel,
}

pub trait Editing {
    type Object: Copy;
    type Error;
    fn make_visible(&mut self, path: Self::Object) -> Result<(), Self::Error>;
    fn visible(&mut self, path: Self::Object) -> Result<bool, Self::Error>;
    fn editing(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn invokes_stop(&mut self) -> Result<bool, Self::Error>;
    fn editor(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn stop(&mut self, editor: Self::Object) -> Result<bool, Self::Error>;
    fn finish(&mut self, path: Self::Object, action: Finish) -> Result<(), Self::Error>;
    fn editable(&mut self, path: Self::Object) -> Result<bool, Self::Error>;
    fn row(&mut self, path: Self::Object) -> Result<i32, Self::Error>;
    fn accepts(&mut self, editor: Self::Object) -> Result<bool, Self::Error>;
    fn prepare(
        &mut self,
        editor: Self::Object,
        path: Self::Object,
        row: i32,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn install(
        &mut self,
        editor: Self::Object,
        path: Self::Object,
        component: Self::Object,
        row: i32,
    ) -> Result<(), Self::Error>;
    fn should_select(&mut self, editor: Self::Object) -> Result<bool, Self::Error>;
    fn select(&mut self, row: i32) -> Result<(), Self::Error>;

    fn begin(&mut self, path: Self::Object) -> Result<bool, Self::Error> {
        self.make_visible(path)?;
        if !self.visible(path)? {
            return Ok(false);
        }
        if self.editing()?.is_some() {
            if self.invokes_stop()? {
                if !self.request(Request::Stop, None)? {
                    return Ok(false);
                }
            } else {
                self.request(Request::Cancel, None)?;
            }
        }
        let Some(editor) = self.editor()? else {
            return Ok(false);
        };
        if !self.editable(path)? {
            return Ok(false);
        }
        let row = self.row(path)?;
        if row < 0 || !self.accepts(editor)? {
            return Ok(false);
        }
        let Some(component) = self.prepare(editor, path, row)? else {
            return Ok(false);
        };
        self.install(editor, path, component, row)?;
        if self.should_select(editor)? {
            self.select(row)?;
        }
        Ok(true)
    }
    fn request(&mut self, op: Request, path: Option<Self::Object>) -> Result<bool, Self::Error> {
        if op == Request::Start {
            return match path {
                Some(p) => self.begin(p),
                None => Ok(false),
            };
        }
        let Some(active) = self.editing()? else {
            return Ok(false);
        };
        match op {
            Request::Stopped => self.finish(active, Finish::Commit)?,
            Request::Canceled => self.finish(active, Finish::Discard)?,
            Request::Cancel => self.finish(active, Finish::Cancel)?,
            Request::Stop => {
                let Some(editor) = self.editor()? else {
                    return Ok(false);
                };
                if !self.stop(editor)? {
                    return Ok(false);
                }
                // An editingStopped notification may already have committed.
                if let Some(p) = self.editing()? {
                    self.finish(p, Finish::Commit)?;
                }
            }
            Request::Complete => {
                if self.invokes_stop()?
                    && let Some(editor) = self.editor()?
                {
                    self.stop(editor)?;
                }
                if let Some(p) = self.editing()? {
                    self.finish(p, Finish::Cancel)?;
                }
            }
            Request::Start => unreachable!(),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Widget {
        path: Option<i32>,
        invoke: bool,
        accept: bool,
        notify: bool,
        finished: Vec<(i32, Finish)>,
        selection: Option<i32>,
    }
    impl Editing for Widget {
        type Object = i32;
        type Error = ();
        fn make_visible(&mut self, _: i32) -> Result<(), ()> {
            Ok(())
        }
        fn visible(&mut self, _: i32) -> Result<bool, ()> {
            Ok(true)
        }
        fn editing(&mut self) -> Result<Option<i32>, ()> {
            Ok(self.path)
        }
        fn invokes_stop(&mut self) -> Result<bool, ()> {
            Ok(self.invoke)
        }
        fn editor(&mut self) -> Result<Option<i32>, ()> {
            Ok(Some(10))
        }
        fn stop(&mut self, _: i32) -> Result<bool, ()> {
            if self.notify {
                self.request(Request::Stopped, None)?;
            }
            Ok(self.accept)
        }
        fn finish(&mut self, p: i32, op: Finish) -> Result<(), ()> {
            self.path = None;
            self.finished.push((p, op));
            Ok(())
        }
        fn editable(&mut self, _: i32) -> Result<bool, ()> {
            Ok(true)
        }
        fn row(&mut self, p: i32) -> Result<i32, ()> {
            Ok(p)
        }
        fn accepts(&mut self, _: i32) -> Result<bool, ()> {
            Ok(true)
        }
        fn prepare(&mut self, _: i32, _: i32, _: i32) -> Result<Option<i32>, ()> {
            Ok(Some(11))
        }
        fn install(&mut self, _: i32, p: i32, _: i32, _: i32) -> Result<(), ()> {
            self.path = Some(p);
            Ok(())
        }
        fn should_select(&mut self, _: i32) -> Result<bool, ()> {
            Ok(true)
        }
        fn select(&mut self, row: i32) -> Result<(), ()> {
            self.selection = Some(row);
            Ok(())
        }
    }
    #[test]
    fn synchronous_stop_commits_once() {
        for notify in [true, false] {
            let mut w = Widget {
                accept: true,
                notify,
                ..Default::default()
            };
            assert_eq!(w.request(Request::Start, Some(2)), Ok(true));
            assert_eq!(w.selection, Some(2));
            assert_eq!(w.request(Request::Stop, None), Ok(true));
            assert_eq!(w.finished, [(2, Finish::Commit)]);
            assert_eq!(w.request(Request::Stop, None), Ok(false));
        }
    }
    #[test]
    fn stop_veto_prevents_another_edit_but_not_forced_completion() {
        let mut w = Widget {
            invoke: true,
            ..Default::default()
        };
        assert_eq!(w.request(Request::Start, Some(2)), Ok(true));
        assert_eq!(w.request(Request::Start, Some(3)), Ok(false));
        assert_eq!(w.path, Some(2));
        assert_eq!(w.request(Request::Complete, None), Ok(true));
        assert_eq!(w.finished, [(2, Finish::Cancel)]);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeIcon {
    Leaf,
    Open,
    Closed,
}
impl NodeIcon {
    pub fn for_node(leaf: bool, expanded: bool) -> Self {
        if leaf {
            Self::Leaf
        } else if expanded {
            Self::Open
        } else {
            Self::Closed
        }
    }
}
#[derive(Clone, Copy)]
pub struct Cell {
    pub selected: bool,
    pub expanded: bool,
    pub leaf: bool,
    pub row: i32,
    pub focus: bool,
}
pub trait Render {
    type Resource;
    type Error;
    fn text(&mut self, cell: Cell) -> Result<Self::Resource, Self::Error>;
    fn set_text(&mut self, text: Self::Resource, focus: bool) -> Result<(), Self::Error>;
    fn foreground(&mut self, selected: bool) -> Result<Self::Resource, Self::Error>;
    fn icon(&mut self, kind: NodeIcon) -> Result<Self::Resource, Self::Error>;
    fn configure(
        &mut self,
        color: Self::Resource,
        icon: Self::Resource,
        selected: bool,
    ) -> Result<(), Self::Error>;
    fn render(&mut self, cell: Cell) -> Result<(), Self::Error> {
        let text = self.text(cell)?;
        self.set_text(text, cell.focus)?;
        let color = self.foreground(cell.selected)?;
        let icon = self.icon(NodeIcon::for_node(cell.leaf, cell.expanded))?;
        self.configure(color, icon, cell.selected)
    }
}
