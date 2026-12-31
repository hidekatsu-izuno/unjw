//! Application-supplied UIDefaults values can call back into their owning table.
pub const TYPES: [(&str, &str, &str); 9] = [
    ("getColor", "Ljava/awt/Color;", "java/awt/Color"),
    ("getIcon", "Ljavax/swing/Icon;", "javax/swing/Icon"),
    ("getFont", "Ljava/awt/Font;", "java/awt/Font"),
    (
        "getBorder",
        "Ljavax/swing/border/Border;",
        "javax/swing/border/Border",
    ),
    ("getDimension", "Ljava/awt/Dimension;", "java/awt/Dimension"),
    ("getInsets", "Ljava/awt/Insets;", "java/awt/Insets"),
    ("getString", "Ljava/lang/String;", "java/lang/String"),
    ("getBoolean", "Z", "java/lang/Boolean"),
    ("getInt", "I", "java/lang/Integer"),
];
pub trait DefaultTable {
    type Object: Copy;
    type Error;
    fn raw_get(&mut self, key: Self::Object) -> Result<Option<Self::Object>, Self::Error>;
    fn raw_put(
        &mut self,
        key: Self::Object,
        value: Option<Self::Object>,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn lazy(&mut self, value: Self::Object) -> Result<bool, Self::Error>;
    fn active(&mut self, value: Self::Object) -> Result<bool, Self::Error>;
    fn create(
        &mut self,
        value: Self::Object,
        lazy: bool,
    ) -> Result<Option<Self::Object>, Self::Error>;
    fn get(&mut self, key: Self::Object) -> Result<Option<Self::Object>, Self::Error> {
        let Some(value) = self.raw_get(key)? else {
            return Ok(None);
        };
        if self.lazy(value)? {
            let result = match self.create(value, true) {
                Ok(result) => result,
                Err(error) => {
                    // A factory may have changed this key before it failed.
                    self.raw_put(key, Some(value))?;
                    return Err(error);
                }
            };
            self.raw_put(key, result)?;
            Ok(result)
        } else if self.active(value)? {
            self.create(value, false)
        } else {
            Ok(Some(value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DefaultTable;

    struct Table {
        entry: Option<u8>,
        calls: u8,
        fail: bool,
    }

    impl DefaultTable for Table {
        type Object = u8;
        type Error = ();

        fn raw_get(&mut self, _: u8) -> Result<Option<u8>, ()> {
            Ok(self.entry)
        }

        fn raw_put(&mut self, _: u8, value: Option<u8>) -> Result<Option<u8>, ()> {
            Ok(std::mem::replace(&mut self.entry, value))
        }

        fn lazy(&mut self, value: u8) -> Result<bool, ()> {
            Ok(matches!(value, 1 | 2))
        }

        fn active(&mut self, value: u8) -> Result<bool, ()> {
            Ok(value == 3)
        }

        fn create(&mut self, value: u8, _: bool) -> Result<Option<u8>, ()> {
            self.calls += 1;
            if self.fail {
                self.entry = None;
                return Err(());
            }
            Ok((value != 2).then_some(10 + self.calls))
        }
    }

    #[test]
    fn lazy_retries_after_exception_and_caches_success() {
        let mut table = Table {
            entry: Some(1),
            calls: 0,
            fail: true,
        };
        assert_eq!(table.get(0), Err(()));
        table.fail = false;
        assert_eq!(table.get(0), Ok(Some(12)));
        assert_eq!(table.get(0), Ok(Some(12)));
        assert_eq!(table.calls, 2);
    }

    #[test]
    fn null_lazy_value_removes_entry_and_active_value_stays_installed() {
        let mut table = Table {
            entry: Some(2),
            calls: 0,
            fail: false,
        };
        assert_eq!(table.get(0), Ok(None));
        assert_eq!(table.entry, None);
        table.entry = Some(3);
        assert_eq!(table.get(0), Ok(Some(12)));
        assert_eq!(table.get(0), Ok(Some(13)));
        assert_eq!(table.entry, Some(3));
    }
}
