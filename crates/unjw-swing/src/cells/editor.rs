//! Shared DefaultCellEditor delegate rules. The component retains its own
//! value, so callbacks can change it while editing is in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Kind {
    Plain,
    Text,
    Check,
    Combo,
}
impl Kind {
    pub const ALL: [Self; 4] = [Self::Plain, Self::Text, Self::Check, Self::Combo];
    pub fn clicks(self) -> i32 {
        if self == Self::Text { 2 } else { 1 }
    }
    pub fn should_select(self, mouse_dragged: bool) -> bool {
        self != Self::Combo || !mouse_dragged
    }
    pub fn accept_action(self, preparing_popup: bool) -> bool {
        self != Self::Combo || !preparing_popup
    }
}
pub fn editable(minimum: i32, clicks: Option<i32>) -> bool {
    clicks.is_none_or(|n| n >= minimum)
}

pub trait ValueAccess {
    type Object: Copy;
    type Error;
    fn set_text(&mut self, text: Self::Object) -> Result<(), Self::Error>;
    fn text(&mut self, value: Option<Self::Object>) -> Result<Self::Object, Self::Error>;
    fn as_boolean(&mut self, value: Self::Object) -> Result<Option<bool>, Self::Error>;
    fn is_true_string(&mut self, value: Self::Object) -> Result<bool, Self::Error>;
    fn check(&mut self, selected: bool) -> Result<(), Self::Error>;
    fn select(&mut self, item: Option<Self::Object>) -> Result<(), Self::Error>;
    fn selected(&mut self) -> Result<Option<Self::Object>, Self::Error>;
    fn editable(&mut self) -> Result<bool, Self::Error>;
    fn equal(&mut self, left: Self::Object, right: Self::Object) -> Result<bool, Self::Error>;
    fn store(&mut self, item: Option<Self::Object>) -> Result<(), Self::Error>;

    fn set_value(&mut self, kind: Kind, value: Option<Self::Object>) -> Result<(), Self::Error> {
        match kind {
            Kind::Plain => self.store(value),
            Kind::Text => {
                let text = self.text(value)?;
                self.set_text(text)
            }
            Kind::Check => {
                let selected = if let Some(v) = value {
                    if let Some(b) = self.as_boolean(v)? {
                        b
                    } else {
                        self.is_true_string(v)?
                    }
                } else {
                    false
                };
                self.check(selected)
            }
            Kind::Combo => {
                self.select(value)?;
                // An uneditable model may reject a new value and retain the
                // previous selection. Re-read after synchronous listeners.
                if !self.editable()?
                    && let Some(current) = self.selected()?
                {
                    let same = if let Some(v) = value {
                        self.equal(v, current)?
                    } else {
                        false
                    };
                    if !same {
                        self.select(None)?;
                    }
                }
                Ok(())
            }
        }
    }
}
