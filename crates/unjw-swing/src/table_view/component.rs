//! Component interactions that need live hit testing and renderer callbacks.
pub trait CellTips {
    type Object: Copy;
    type Error;
    fn column(&mut self) -> Result<i32, Self::Error>;
    fn row(&mut self) -> Result<i32, Self::Error>;
    fn renderer(&mut self, row: i32, column: i32) -> Result<Option<Self::Object>, Self::Error>;
    fn cell_tip(
        &mut self,
        component: Self::Object,
        row: i32,
        column: i32,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn table_tip(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn tooltip(&mut self) -> Result<Option<Self::Object>, Self::Error> {
        let col = self.column()?;
        let row = self.row()?;
        if row != -1
            && col != -1
            && let Some(component) = self.renderer(row, col)?
            && let Some(tip) = self.cell_tip(component, row, col)?
        {
            return Ok(Some(tip));
        }
        self.table_tip()
    }
}

pub trait EnclosingPane {
    type Object: Copy;
    type Error;
    fn pane(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn header(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn set_header(
        &mut self,
        pane: Self::Object,
        header: Option<Self::Object>,
    ) -> Result<(), Self::Error>;
    fn border(&mut self, pane: Self::Object) -> Result<Option<Self::Object>, Self::Error>;
    fn corner(&mut self, pane: Self::Object) -> Result<Option<Self::Object>, Self::Error>;
    fn ui_resource(&mut self, object: Self::Object) -> Result<bool, Self::Error>;
    fn default_border(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn default_corner(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn set_border(&mut self, pane: Self::Object, border: Self::Object) -> Result<(), Self::Error>;
    fn set_corner(
        &mut self,
        pane: Self::Object,
        corner: Option<Self::Object>,
    ) -> Result<(), Self::Error>;
    fn configure(&mut self, install: bool, ui_only: bool) -> Result<(), Self::Error> {
        let Some(pane) = self.pane()? else {
            return Ok(());
        };
        if !ui_only {
            let header = if install { self.header()? } else { None };
            self.set_header(pane, header)?;
        }
        if install {
            let previous = self.border(pane)?;
            if (previous.is_none() || self.ui_resource(previous.unwrap())?)
                && let Some(new) = self.default_border()?
            {
                self.set_border(pane, new)?;
            }
        }
        let old = self.corner(pane)?;
        let replace = match old {
            None => install,
            Some(c) => self.ui_resource(c)?,
        };
        if replace {
            let corner = if install {
                self.default_corner()?
            } else {
                None
            };
            self.set_corner(pane, corner)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Pane {
        corner: Option<u8>,
        border: Option<u8>,
        header: Option<u8>,
        active: bool,
    }
    impl EnclosingPane for Pane {
        type Object = u8;
        type Error = ();
        fn pane(&mut self) -> Result<Option<u8>, ()> {
            Ok(self.active.then_some(7))
        }
        fn header(&mut self) -> Result<Option<u8>, ()> {
            Ok(Some(5))
        }
        fn set_header(&mut self, _: u8, h: Option<u8>) -> Result<(), ()> {
            self.header = h;
            Ok(())
        }
        fn border(&mut self, _: u8) -> Result<Option<u8>, ()> {
            Ok(self.border)
        }
        fn corner(&mut self, _: u8) -> Result<Option<u8>, ()> {
            Ok(self.corner)
        }
        fn ui_resource(&mut self, o: u8) -> Result<bool, ()> {
            Ok(o < 3)
        }
        fn default_border(&mut self) -> Result<Option<u8>, ()> {
            Ok(Some(1))
        }
        fn default_corner(&mut self) -> Result<Option<u8>, ()> {
            Ok(Some(2))
        }
        fn set_border(&mut self, _: u8, b: u8) -> Result<(), ()> {
            self.border = Some(b);
            Ok(())
        }
        fn set_corner(&mut self, _: u8, c: Option<u8>) -> Result<(), ()> {
            self.corner = c;
            Ok(())
        }
    }
    #[test]
    fn table_only_replaces_ui_resources() {
        let mut p = Pane::default();
        p.configure(true, false).unwrap();
        assert_eq!(p.header, None);
        p.active = true;
        p.configure(true, false).unwrap();
        assert_eq!((p.header, p.border, p.corner), (Some(5), Some(1), Some(2)));
        p.configure(false, false).unwrap();
        assert_eq!((p.header, p.border, p.corner), (None, Some(1), None));
        p.border = Some(4);
        p.corner = Some(6);
        p.configure(true, true).unwrap();
        p.configure(false, false).unwrap();
        assert_eq!((p.header, p.border, p.corner), (None, Some(4), Some(6)));
    }
}
