//! Default cell-renderer selection, lazy materialization and state reuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    Object,
    Number,
    Decimal,
    Date,
    Icon,
    Boolean,
}
impl Renderer {
    pub const DEFAULTS: [(&'static str, Self); 8] = [
        ("java/lang/Object", Self::Object),
        ("java/lang/Number", Self::Number),
        ("java/lang/Float", Self::Decimal),
        ("java/lang/Double", Self::Decimal),
        ("java/util/Date", Self::Date),
        ("javax/swing/Icon", Self::Icon),
        ("javax/swing/ImageIcon", Self::Icon),
        ("java/lang/Boolean", Self::Boolean),
    ];
    pub fn alignment(self) -> Option<i32> {
        match self {
            Self::Boolean | Self::Icon => Some(0),
            Self::Number | Self::Decimal => Some(11),
            _ => None,
        }
    }
}
/// Each class owns its own renderer. In particular Float and Double do not
/// share a cached formatter or label even though both use DoubleRenderer.
pub trait Registry {
    type Handle: Copy;
    type Error;
    fn equal(&self, a: Self::Handle, b: Self::Handle) -> Result<bool, Self::Error>;
    fn get(&mut self, class: Self::Handle) -> Result<Option<Self::Handle>, Self::Error>;
    fn materialize(&mut self, class: Self::Handle) -> Result<Self::Handle, Self::Error>;
    fn put(&mut self, class: Self::Handle, value: Self::Handle) -> Result<(), Self::Error>;
    fn parent(&mut self, class: Self::Handle) -> Result<Option<Self::Handle>, Self::Error>;
    fn fallback(
        &mut self,
        class: Option<Self::Handle>,
    ) -> Result<Option<Self::Handle>, Self::Error>;
    fn lookup(
        &mut self,
        class: Option<Self::Handle>,
        object: Self::Handle,
    ) -> Result<Option<Self::Handle>, Self::Error> {
        let Some(class) = class else {
            return Ok(None);
        };
        if let Some(renderer) = self.get(class)? {
            // The class itself marks an unmaterialized entry in the guest map.
            if !self.equal(renderer, class)? {
                return Ok(Some(renderer));
            }
            let renderer = self.materialize(class)?;
            self.put(class, renderer)?;
            return Ok(Some(renderer));
        }
        let mut parent = self.parent(class)?;
        if parent.is_none() && !self.equal(class, object)? {
            parent = Some(object);
        }
        self.fallback(parent)
    }
}
pub fn formatted<T: Copy, E>(
    formatter: Option<T>,
    value: Option<T>,
    empty: Option<T>,
    make: impl FnOnce() -> Result<T, E>,
    format: impl FnOnce(T, T) -> Result<Option<T>, E>,
) -> Result<(T, Option<T>), E> {
    let formatter = match formatter {
        Some(f) => f,
        None => make()?,
    };
    let text = match value {
        Some(v) => format(formatter, v)?,
        None => empty,
    };
    Ok((formatter, text))
}
pub trait Checkbox {
    type Value;
    type Error;
    fn colors(&mut self, selected: bool) -> Result<(), Self::Error>;
    fn checked(&mut self, value: Option<Self::Value>) -> Result<(), Self::Error>;
    fn border(&mut self, focus: bool) -> Result<(), Self::Error>;
    fn render(
        &mut self,
        value: Option<Self::Value>,
        selected: bool,
        focus: bool,
    ) -> Result<(), Self::Error> {
        self.colors(selected)?;
        self.checked(value)?;
        self.border(focus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn null_values_clear_text_without_discarding_the_cached_formatter() {
        let (formatter, text) =
            formatted::<i32, ()>(None, Some(5), Some(0), || Ok(2), |f, v| Ok(Some(f * v))).unwrap();
        assert_eq!(text, Some(10));
        assert_eq!(
            formatted::<i32, ()>(Some(formatter), None, Some(0), || panic!(), |_, _| panic!())
                .unwrap(),
            (2, Some(0))
        );
    }
}
