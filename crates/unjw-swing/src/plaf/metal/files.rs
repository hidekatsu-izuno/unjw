use super::*;
use crate::plaf::basic::{FileChooserColors, FileChooserPanel, FileChooserTheme};

pub type MetalFileChooserUI = FileChooserPanel<MetalTheme>;
impl FileChooserTheme for MetalTheme {
    fn default_theme() -> Self {
        OCEAN_THEME
    }
    fn chooser_colors(&self) -> FileChooserColors {
        FileChooserColors {
            foreground: self.black,
            background: self.white,
            selection: self.primary[2],
            outline: self.secondary[0],
        }
    }
}
