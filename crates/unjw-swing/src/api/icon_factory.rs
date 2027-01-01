//! Java-facing factories for the Rust Basic and Metal icon painters.
use super::*;
use crate::{
    graphics::Icon,
    plaf::{basic::BasicIconFactory as B, metal::MetalIconFactory as M},
};
pub const BASIC: &str = "javax/swing/plaf/basic/BasicIconFactory";
pub const METAL: &str = "javax/swing/plaf/metal/MetalIconFactory";
pub const CHECK: &str = "javax/swing/plaf/metal/MetalCheckBoxIcon";
pub const COMBO: &str = "javax/swing/plaf/metal/MetalComboBoxIcon";
pub const FOLDER: &str = "javax/swing/plaf/metal/MetalIconFactory$FolderIcon16";
pub const FILE: &str = "javax/swing/plaf/metal/MetalIconFactory$FileIcon16";
pub const TREE_FOLDER: &str = "javax/swing/plaf/metal/MetalIconFactory$TreeFolderIcon";
pub const LEAF: &str = "javax/swing/plaf/metal/MetalIconFactory$TreeLeafIcon";
pub const TREE: &str = "javax/swing/plaf/metal/MetalIconFactory$TreeControlIcon";
pub const CLOSE: &str = "javax/swing/plaf/metal/MetalIconFactory$PaletteCloseIcon";
pub const PAINT: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;II)V";
pub const ICON_REF: &str = "Ljavax/swing/Icon;";
pub const GET: &str = "()Ljavax/swing/Icon;";
pub const TOGGLE: &str = "(Z)Ljavax/swing/Icon;";
pub const SIZE: &str = "(I)Ljavax/swing/Icon;";
pub const METAL_NAMES: &[&str] = &[
    "FileChooserDetailViewIcon",
    "FileChooserHomeFolderIcon",
    "FileChooserListViewIcon",
    "FileChooserNewFolderIcon",
    "FileChooserUpFolderIcon",
    "InternalFrameAltMaximizeIcon",
    "InternalFrameCloseIcon",
    "InternalFrameDefaultMenuIcon",
    "InternalFrameMaximizeIcon",
    "InternalFrameMinimizeIcon",
    "RadioButtonIcon",
    "CheckBoxIcon",
    "TreeComputerIcon",
    "TreeFloppyDriveIcon",
    "TreeFolderIcon",
    "TreeHardDriveIcon",
    "TreeLeafIcon",
    "TreeControlIcon",
    "MenuArrowIcon",
    "MenuItemArrowIcon",
    "CheckBoxMenuItemIcon",
    "RadioButtonMenuItemIcon",
    "HorizontalSliderThumbIcon",
    "VerticalSliderThumbIcon",
    "FolderIcon16",
    "FileIcon16",
    "PaletteCloseIcon",
];
pub const BASIC_NAMES: &[&str] = &[
    "EmptyFrameIcon",
    "CheckBoxIcon",
    "RadioButtonIcon",
    "CheckBoxMenuItemIcon",
    "RadioButtonMenuItemIcon",
    "MenuItemCheckIcon",
    "MenuItemArrowIcon",
    "MenuArrowIcon",
];
pub const OFFSET: i32 = 32;
pub const DOWN: i32 = 27;
pub const DRAW_CHECK: i32 = 28;
pub const STEEL: i32 = 1 << 16;
pub fn basic(id: i32) -> Option<B> {
    [
        B::EmptyFrame,
        B::CheckBox,
        B::RadioButton,
        B::CheckBoxMenuItem,
        B::RadioButtonMenuItem,
        B::MenuItemCheck,
        B::MenuItemArrow,
        B::MenuArrow,
    ]
    .get(id.checked_sub(OFFSET)? as usize)
    .copied()
}
pub fn metal(id: i32, param: i32) -> Option<M> {
    Some(match id {
        0 => M::Details,
        1 => M::HomeFolder,
        2 => M::List,
        3 => M::NewFolder,
        4 => M::UpFolder,
        5 => M::Restore(param),
        6 => M::Close(param),
        7 => M::FrameMenu,
        8 => M::Maximize(param),
        9 => M::Minimize(param),
        10 => M::RadioButton,
        11 => M::CheckBox,
        12 => M::Computer,
        13 => M::FloppyDrive,
        14 | 24 => M::Folder,
        15 => M::HardDrive,
        16 | 25 => M::Leaf,
        17 => M::TreeControl(param != 0),
        18 => M::MenuArrow,
        19 => M::MenuItemArrow,
        20 => M::CheckBoxMenuItem,
        21 => M::RadioButtonMenuItem,
        22 => M::HorizontalThumb,
        23 => M::VerticalThumb,
        26 => M::Close(7),
        _ => return None,
    })
}
pub fn dimensions(id: i32) -> (i32, i32) {
    if let Some(b) = basic(id) {
        let icon = b.icon(false, 0);
        return (icon.icon_width(), icon.icon_height());
    }
    if id == DOWN {
        return (10, 5);
    }
    if matches!(id, 24 | 25) {
        return (16, 16);
    }
    let d = metal(id, 16)
        .expect("known Metal factory icon")
        .dimensions();
    (d.width, d.height)
}
pub fn tag(n: &str) -> Option<i32> {
    if n == CHECK {
        return Some(11);
    }
    if n == COMBO {
        return Some(DOWN);
    }
    let (factory, key) = n.rsplit_once('$')?;
    let (names, base) = match factory {
        BASIC => (BASIC_NAMES, OFFSET),
        METAL => (METAL_NAMES, 0),
        _ => return None,
    };
    names
        .iter()
        .position(|&k| k == key)
        .map(|i| base + i as i32)
}
pub fn binding(n: &str) -> bool {
    matches!(n, BASIC | METAL) || tag(n).is_some()
}
pub fn sized(id: i32) -> bool {
    matches!(id, 5 | 6 | 8 | 9)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    f.interfaces.push("java/io/Serializable".into());
    if matches!(n, BASIC | METAL) {
        f.declare_method(a, "<init>", "()V");
        let names = if n == BASIC {
            BASIC_NAMES
        } else {
            for (k, value) in [("DARK", 0), ("LIGHT", 1)] {
                let idx = f.literal(Literal::Integer(value));
                f.declare_field(PUBLIC | STATIC | FINAL, k, "Z");
                f.fields.last_mut().unwrap().constant = Some(idx);
            }
            f.declare_method(a | STATIC, "getMenuItemCheckIcon", GET);
            &METAL_NAMES[..24]
        };
        for (i, key) in names.iter().enumerate() {
            let d = if n == METAL && sized(i as i32) {
                SIZE
            } else if n == METAL && i == 17 {
                TOGGLE
            } else {
                GET
            };
            let name = if *key == "EmptyFrameIcon" {
                "createEmptyFrameIcon".into()
            } else {
                format!("get{key}")
            };
            f.declare_method(a | STATIC, &name, d);
            if d == GET {
                f.declare_field(PRIVATE | STATIC, key, ICON_REF);
            }
        }
        return;
    }
    if matches!(n, TREE_FOLDER | LEAF) {
        f.super_class = Some(if n == TREE_FOLDER { FOLDER } else { FILE }.into());
        f.declare_method(a, "<init>", "()V");
        for k in ["getShift", "getAdditionalHeight"] {
            f.declare_method(a, k, "()I");
        }
        return;
    }
    let id = tag(n).unwrap();
    f.interfaces.push(resources::ICON.into());
    if !matches!(n, COMBO | FILE | FOLDER | TREE) && !matches!(id, 32 | 33) {
        f.interfaces.push(resources::RESOURCE.into());
    }
    let init = if sized(id) {
        f.declare_field(PRIVATE, "size", "I");
        "(I)V"
    } else if n == TREE {
        f.declare_field(PROTECTED, "isLight", "Z");
        "(Z)V"
    } else {
        "()V"
    };
    f.declare_method(a, "<init>", init);
    f.declare_method(a, "paintIcon", PAINT);
    for k in ["getIconWidth", "getIconHeight"] {
        f.declare_method(a, k, "()I");
    }
    if matches!(n, FOLDER | FILE) {
        for k in ["getShift", "getAdditionalHeight"] {
            f.declare_method(a, k, "()I");
        }
    }
    if n == TREE {
        f.declare_method(a, "paintMe", PAINT);
    }
    if n == CHECK {
        f.declare_method(PROTECTED | NATIVE, "getControlSize", "()I");
        f.declare_method(PROTECTED | NATIVE, "drawCheck", PAINT);
    }
}
