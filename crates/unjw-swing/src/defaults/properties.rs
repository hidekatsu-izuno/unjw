//! Only properties that the application has not explicitly set may be
//! replaced by a new look and feel. Each property has its own ownership bit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Boolean,
    Number,
    Character,
    Focus(i32),
}

#[derive(Clone, Copy)]
pub struct Property {
    pub name: &'static str,
    pub owner: &'static str,
    pub kind: Kind,
}

const COMPONENT: &str = "javax/swing/JComponent";
const BUTTON: &str = "javax/swing/AbstractButton";
const SPLIT: &str = "javax/swing/JSplitPane";
const PASSWORD: &str = "javax/swing/JPasswordField";

impl Property {
    pub fn setter(self) -> String {
        if matches!(self.kind, Kind::Focus(_)) {
            return "setFocusTraversalKeys".into();
        }
        format!(
            "set{}{}",
            self.name[..1].to_ascii_uppercase(),
            &self.name[1..]
        )
    }
    pub fn descriptor(self) -> &'static str {
        match self.kind {
            Kind::Boolean => "(Z)V",
            Kind::Number => "(I)V",
            Kind::Character => "(C)V",
            Kind::Focus(_) => "(ILjava/util/Set;)V",
        }
    }
}

use Kind::*;
pub const PROPERTIES: [Property; 15] = [
    Property {
        name: "opaque",
        owner: COMPONENT,
        kind: Boolean,
    },
    Property {
        name: "autoscrolls",
        owner: COMPONENT,
        kind: Boolean,
    },
    Property {
        name: "focusTraversalKeysForward",
        owner: COMPONENT,
        kind: Focus(0),
    },
    Property {
        name: "focusTraversalKeysBackward",
        owner: COMPONENT,
        kind: Focus(1),
    },
    Property {
        name: "borderPainted",
        owner: BUTTON,
        kind: Boolean,
    },
    Property {
        name: "rolloverEnabled",
        owner: BUTTON,
        kind: Boolean,
    },
    Property {
        name: "iconTextGap",
        owner: BUTTON,
        kind: Number,
    },
    Property {
        name: "contentAreaFilled",
        owner: BUTTON,
        kind: Boolean,
    },
    Property {
        name: "dividerSize",
        owner: SPLIT,
        kind: Number,
    },
    Property {
        name: "oneTouchExpandable",
        owner: SPLIT,
        kind: Boolean,
    },
    Property {
        name: "echoChar",
        owner: PASSWORD,
        kind: Character,
    },
    Property {
        name: "rowHeight",
        owner: "javax/swing/JTable",
        kind: Number,
    },
    Property {
        name: "rowHeight",
        owner: "javax/swing/JTree",
        kind: Number,
    },
    Property {
        name: "scrollsOnExpand",
        owner: "javax/swing/JTree",
        kind: Boolean,
    },
    Property {
        name: "showsRootHandles",
        owner: "javax/swing/JTree",
        kind: Boolean,
    },
];

pub fn setter_bits(owner: &str, name: &str, desc: &str) -> i32 {
    PROPERTIES
        .iter()
        .enumerate()
        .filter(|(_, p)| p.owner == owner && p.descriptor() == desc && p.setter() == name)
        .fold(0, |bits, (i, _)| bits | (1 << i))
}

pub fn install(name: &[u16], explicit: i32, available: i32) -> i32 {
    for (index, p) in PROPERTIES.iter().enumerate() {
        if available & (1 << index) != 0 && name.iter().copied().eq(p.name.encode_utf16()) {
            return if explicit & (1 << index) != 0 {
                0
            } else {
                1 << index
            };
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tree_and_table_install_row_height_independently() {
        let table = setter_bits("javax/swing/JTable", "setRowHeight", "(I)V");
        let tree = setter_bits("javax/swing/JTree", "setRowHeight", "(I)V");
        let row: Vec<_> = "rowHeight".encode_utf16().collect();
        assert_ne!(table, 0);
        assert_ne!(tree, 0);
        assert_eq!(table & tree, 0);
        assert_eq!(install(&row, tree, table), table);
        assert_eq!(install(&row, tree, tree), 0);
        assert_eq!(install(&row, 0, 0), -1);
        assert_eq!(
            setter_bits("javax/swing/JTable", "setRowHeight", "(II)V"),
            0
        );
    }
    #[test]
    fn application_ownership_is_independent_of_value_and_other_properties() {
        let opaque = setter_bits(COMPONENT, "setOpaque", "(Z)V");
        let scroll = setter_bits(COMPONENT, "setAutoscrolls", "(Z)V");
        let available = opaque | scroll;
        let property = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        assert_eq!(install(&property("opaque"), 0, available), opaque);
        assert_eq!(install(&property("opaque"), opaque, available), 0);
        assert_eq!(install(&property("autoscrolls"), opaque, available), scroll);
        assert_eq!(install(&property("dividerSize"), opaque, available), -1);
    }
}
