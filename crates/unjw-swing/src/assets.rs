//! Runtime resources exposed through Class.getResource and ClassLoader.
//! Keep the original package paths for application lookups.
#[rustfmt::skip]
pub const FILES: &[(&str, &[u8])] = &[
    ("javax/swing/plaf/basic/icons/JavaCup16.png", include_bytes!("../resources/plaf/basic/icons/JavaCup16.png")),
    ("javax/swing/plaf/basic/icons/image-delayed.png", include_bytes!("../resources/plaf/basic/icons/image-delayed.png")),
    ("javax/swing/plaf/basic/icons/image-failed.png", include_bytes!("../resources/plaf/basic/icons/image-failed.png")),
    ("javax/swing/plaf/metal/icons/Error.gif", include_bytes!("../resources/plaf/metal/icons/Error.gif")),
    ("javax/swing/plaf/metal/icons/Inform.gif", include_bytes!("../resources/plaf/metal/icons/Inform.gif")),
    ("javax/swing/plaf/metal/icons/Question.gif", include_bytes!("../resources/plaf/metal/icons/Question.gif")),
    ("javax/swing/plaf/metal/icons/Warn.gif", include_bytes!("../resources/plaf/metal/icons/Warn.gif")),
    ("javax/swing/plaf/metal/icons/ocean/close-pressed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/close-pressed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/close.gif", include_bytes!("../resources/plaf/metal/icons/ocean/close.gif")),
    ("javax/swing/plaf/metal/icons/ocean/collapsed-rtl.gif", include_bytes!("../resources/plaf/metal/icons/ocean/collapsed-rtl.gif")),
    ("javax/swing/plaf/metal/icons/ocean/collapsed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/collapsed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/computer.gif", include_bytes!("../resources/plaf/metal/icons/ocean/computer.gif")),
    ("javax/swing/plaf/metal/icons/ocean/directory.gif", include_bytes!("../resources/plaf/metal/icons/ocean/directory.gif")),
    ("javax/swing/plaf/metal/icons/ocean/error.png", include_bytes!("../resources/plaf/metal/icons/ocean/error.png")),
    ("javax/swing/plaf/metal/icons/ocean/expanded.gif", include_bytes!("../resources/plaf/metal/icons/ocean/expanded.gif")),
    ("javax/swing/plaf/metal/icons/ocean/file.gif", include_bytes!("../resources/plaf/metal/icons/ocean/file.gif")),
    ("javax/swing/plaf/metal/icons/ocean/floppy.gif", include_bytes!("../resources/plaf/metal/icons/ocean/floppy.gif")),
    ("javax/swing/plaf/metal/icons/ocean/hardDrive.gif", include_bytes!("../resources/plaf/metal/icons/ocean/hardDrive.gif")),
    ("javax/swing/plaf/metal/icons/ocean/homeFolder.gif", include_bytes!("../resources/plaf/metal/icons/ocean/homeFolder.gif")),
    ("javax/swing/plaf/metal/icons/ocean/iconify-pressed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/iconify-pressed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/iconify.gif", include_bytes!("../resources/plaf/metal/icons/ocean/iconify.gif")),
    ("javax/swing/plaf/metal/icons/ocean/info.png", include_bytes!("../resources/plaf/metal/icons/ocean/info.png")),
    ("javax/swing/plaf/metal/icons/ocean/maximize-pressed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/maximize-pressed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/maximize.gif", include_bytes!("../resources/plaf/metal/icons/ocean/maximize.gif")),
    ("javax/swing/plaf/metal/icons/ocean/menu.gif", include_bytes!("../resources/plaf/metal/icons/ocean/menu.gif")),
    ("javax/swing/plaf/metal/icons/ocean/minimize-pressed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/minimize-pressed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/minimize.gif", include_bytes!("../resources/plaf/metal/icons/ocean/minimize.gif")),
    ("javax/swing/plaf/metal/icons/ocean/newFolder.gif", include_bytes!("../resources/plaf/metal/icons/ocean/newFolder.gif")),
    ("javax/swing/plaf/metal/icons/ocean/paletteClose-pressed.gif", include_bytes!("../resources/plaf/metal/icons/ocean/paletteClose-pressed.gif")),
    ("javax/swing/plaf/metal/icons/ocean/paletteClose.gif", include_bytes!("../resources/plaf/metal/icons/ocean/paletteClose.gif")),
    ("javax/swing/plaf/metal/icons/ocean/question.png", include_bytes!("../resources/plaf/metal/icons/ocean/question.png")),
    ("javax/swing/plaf/metal/icons/ocean/upFolder.gif", include_bytes!("../resources/plaf/metal/icons/ocean/upFolder.gif")),
    ("javax/swing/plaf/metal/icons/ocean/warning.png", include_bytes!("../resources/plaf/metal/icons/ocean/warning.png")),
    ("javax/swing/plaf/metal/icons/sortDown.png", include_bytes!("../resources/plaf/metal/icons/sortDown.png")),
    ("javax/swing/plaf/metal/icons/sortUp.png", include_bytes!("../resources/plaf/metal/icons/sortUp.png")),
    ("javax/swing/plaf/metal/sounds/FrameClose.wav", include_bytes!("../resources/plaf/metal/sounds/FrameClose.wav")),
    ("javax/swing/plaf/metal/sounds/FrameMaximize.wav", include_bytes!("../resources/plaf/metal/sounds/FrameMaximize.wav")),
    ("javax/swing/plaf/metal/sounds/FrameMinimize.wav", include_bytes!("../resources/plaf/metal/sounds/FrameMinimize.wav")),
    ("javax/swing/plaf/metal/sounds/FrameRestoreDown.wav", include_bytes!("../resources/plaf/metal/sounds/FrameRestoreDown.wav")),
    ("javax/swing/plaf/metal/sounds/FrameRestoreUp.wav", include_bytes!("../resources/plaf/metal/sounds/FrameRestoreUp.wav")),
    ("javax/swing/plaf/metal/sounds/MenuItemCommand.wav", include_bytes!("../resources/plaf/metal/sounds/MenuItemCommand.wav")),
    ("javax/swing/plaf/metal/sounds/OptionPaneError.wav", include_bytes!("../resources/plaf/metal/sounds/OptionPaneError.wav")),
    ("javax/swing/plaf/metal/sounds/OptionPaneInformation.wav", include_bytes!("../resources/plaf/metal/sounds/OptionPaneInformation.wav")),
    ("javax/swing/plaf/metal/sounds/OptionPaneQuestion.wav", include_bytes!("../resources/plaf/metal/sounds/OptionPaneQuestion.wav")),
    ("javax/swing/plaf/metal/sounds/OptionPaneWarning.wav", include_bytes!("../resources/plaf/metal/sounds/OptionPaneWarning.wav")),
    ("javax/swing/plaf/metal/sounds/PopupMenuPopup.wav", include_bytes!("../resources/plaf/metal/sounds/PopupMenuPopup.wav")),
    ("javax/swing/text/html/default.css", include_bytes!("../resources/default.css")),
    ("javax/swing/text/html/parser/html32.bdtd", include_bytes!("../resources/html32.bdtd")),
    ("javax/swing/text/rtf/charsets/NeXT.txt", include_bytes!("../resources/charsets/NeXT.txt")),
    ("javax/swing/text/rtf/charsets/ansi.txt", include_bytes!("../resources/charsets/ansi.txt")),
    ("javax/swing/text/rtf/charsets/cpg437.txt", include_bytes!("../resources/charsets/cpg437.txt")),
    ("javax/swing/text/rtf/charsets/cpg850.txt", include_bytes!("../resources/charsets/cpg850.txt")),
    ("javax/swing/text/rtf/charsets/mac.txt", include_bytes!("../resources/charsets/mac.txt")),
];

#[cfg(test)]
mod tests {
    use super::FILES;
    #[test]
    fn unique_package_paths() {
        assert_eq!(FILES.len(), 53);
        assert!(FILES.windows(2).all(|p| p[0].0 < p[1].0));
        assert!(
            FILES
                .iter()
                .all(|(name, data)| name.starts_with("javax/swing/")
                    && !name.ends_with(".class")
                    && !data.is_empty())
        );
    }
}
