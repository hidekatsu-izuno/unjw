//! Data flavor selection, drag actions and property transfer. Clipboard
//! access and property access are supplied by the embedding runtime.
use crate::panes::Point;
pub const NONE: i32 = 0;
pub const COPY: i32 = 1;
pub const MOVE: i32 = 2;
pub const COPY_OR_MOVE: i32 = 3;
pub const LINK: i32 = 1 << 30;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropLocation {
    pub point: Point,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferError {
    NotDrop,
    UnsupportedAction,
    UnsupportedFlavor,
    ClipboardUnavailable,
}
pub trait Transferable {
    type Value;
    fn flavors(&self) -> &[String];
    fn data(&self, flavor: &str) -> Result<Self::Value, TransferError>;
    fn supported(&self, flavor: &str) -> bool {
        self.flavors().iter().any(|s| s == flavor)
    }
}
struct DropInfo {
    location: DropLocation,
    user: i32,
    source: i32,
    action: Option<i32>,
    show: Option<bool>,
}
pub struct TransferSupport<'a, T: Transferable> {
    pub component: usize,
    pub transferable: &'a T,
    drop: Option<DropInfo>,
}
impl<'a, T: Transferable> TransferSupport<'a, T> {
    pub fn new(component: usize, transferable: &'a T) -> Self {
        Self {
            component,
            transferable,
            drop: None,
        }
    }
    pub fn for_drop(
        component: usize,
        transferable: &'a T,
        location: DropLocation,
        user: i32,
        source: i32,
    ) -> Self {
        Self {
            component,
            transferable,
            drop: Some(DropInfo {
                location,
                user,
                source,
                action: None,
                show: None,
            }),
        }
    }
    fn info(&self) -> Result<&DropInfo, TransferError> {
        self.drop.as_ref().ok_or(TransferError::NotDrop)
    }
    pub fn is_drop(&self) -> bool {
        self.drop.is_some()
    }
    pub fn drop_location(&self) -> Result<DropLocation, TransferError> {
        Ok(self.info()?.location)
    }
    pub fn set_show_drop_location(&mut self, show: bool) -> Result<(), TransferError> {
        self.drop.as_mut().ok_or(TransferError::NotDrop)?.show = Some(show);
        Ok(())
    }
    pub fn show_drop_location(&self, can_import: bool) -> Result<bool, TransferError> {
        Ok(self.info()?.show.unwrap_or(can_import))
    }
    pub fn set_drop_action(&mut self, action: i32) -> Result<(), TransferError> {
        let info = self.drop.as_mut().ok_or(TransferError::NotDrop)?;
        if !matches!(action & info.source, COPY | MOVE | LINK) {
            return Err(TransferError::UnsupportedAction);
        }
        info.action = Some(action);
        Ok(())
    }
    pub fn drop_action(&self) -> Result<i32, TransferError> {
        let info = self.info()?;
        Ok(info.action.unwrap_or(info.user))
    }
    pub fn user_drop_action(&self) -> Result<i32, TransferError> {
        Ok(self.info()?.user)
    }
    pub fn source_drop_actions(&self) -> Result<i32, TransferError> {
        Ok(self.info()?.source)
    }
}
#[derive(Default)]
pub struct TransferHandler {
    pub property: Option<String>,
    pub drag_image: Option<usize>,
    pub drag_image_offset: Point,
}
impl TransferHandler {
    pub fn source_actions(&self, readable: impl FnOnce(&str) -> bool) -> i32 {
        if self.property.as_deref().is_some_and(readable) {
            COPY
        } else {
            NONE
        }
    }
    pub fn export_as_drag(mouse: bool, action: i32, supported: i32) -> i32 {
        if mouse && matches!(action, COPY | MOVE | LINK) && supported & action != 0 {
            action
        } else {
            NONE
        }
    }
    pub fn export_to_clipboard<T>(
        action: i32,
        supported: i32,
        create: impl FnOnce() -> Option<T>,
        mut write: impl FnMut(&T) -> Result<(), TransferError>,
        done: impl FnOnce(Option<&T>, i32),
    ) -> Result<(), TransferError> {
        if matches!(action, COPY | MOVE) && supported & action != 0 {
            if let Some(data) = create() {
                let result = write(&data);
                done(Some(&data), if result.is_ok() { action } else { NONE });
                return result;
            }
        }
        done(None, NONE);
        Ok(())
    }
    pub fn import_data<T: Transferable>(
        &self,
        support: &TransferSupport<T>,
        mut accepts: impl FnMut(&str, &str) -> bool,
        set: impl FnOnce(&str, T::Value) -> bool,
    ) -> bool {
        let Some(property) = self.property.as_deref() else {
            return false;
        };
        let Some(flavor) = support
            .transferable
            .flavors()
            .iter()
            .find(|s| accepts(property, s))
        else {
            return false;
        };
        support
            .transferable
            .data(flavor)
            .is_ok_and(|v| set(property, v))
    }
}
