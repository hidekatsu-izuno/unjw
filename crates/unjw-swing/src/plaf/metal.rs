use crate::defaults::{UIDefaults, Value};
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MetalTheme {
    pub name: &'static str,
    pub primary: [u32; 3],
    pub secondary: [u32; 3],
    pub black: u32,
    pub white: u32,
}
impl MetalTheme {
    pub const fn steel() -> Self {
        Self {
            name: "Steel",
            primary: [0xff666699, 0xff9999cc, 0xffccccff],
            secondary: [0xff666666, 0xff999999, 0xffcccccc],
            black: 0xff000000,
            white: 0xffffffff,
        }
    }
    pub const fn ocean() -> Self {
        Self {
            name: "Ocean",
            primary: [0xff6382bf, 0xffa3b8cc, 0xffb8cfe5],
            secondary: [0xff7a8a99, 0xffb8cfe5, 0xffeeeeee],
            black: 0xff333333,
            white: 0xffffffff,
        }
    }
    pub fn defaults(self) -> UIDefaults {
        let mut d = UIDefaults::default();
        let [p1, p2, p3] = self.primary;
        let [s1, s2, s3] = self.secondary;
        for (key, value) in [
            ("control", s3),
            ("controlShadow", s2),
            ("controlDkShadow", s1),
            ("controlHighlight", self.white),
            ("controlText", self.black),
            ("text", self.white),
            ("textText", self.black),
            ("textHighlight", p3),
            ("textHighlightText", self.black),
            ("textInactiveText", s2),
            ("activeCaption", p3),
            ("inactiveCaption", s3),
            ("window", self.white),
            ("windowText", self.black),
            ("desktop", p2),
            ("menu", s3),
            ("menuText", self.black),
            ("Button.background", s3),
            ("Button.foreground", self.black),
            ("Button.focus", p2),
            ("Button.select", p3),
            ("Label.foreground", self.black),
            ("Label.background", s3),
            ("Separator.foreground", p1),
            ("MenuItem.selectionBackground", p2),
        ] {
            d.put(key, Some(Value::Color(value)));
        }
        d
    }
}
pub const DEFAULT_METAL_THEME: MetalTheme = MetalTheme::steel();
pub const OCEAN_THEME: MetalTheme = MetalTheme::ocean();
