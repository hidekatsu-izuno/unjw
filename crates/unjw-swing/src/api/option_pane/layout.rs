//! BasicOptionPaneUI.ButtonAreaLayout. Child sizes are measured by AWT and
//! arranged in visual order, preserving the original order of the children.
use super::*;
pub const TYPE: &str = "javax/swing/plaf/basic/BasicOptionPaneUI$ButtonAreaLayout";
pub const SIZE: &str = "(Ljava/awt/Container;)Ljava/awt/Dimension;";
pub const PROPS: [(&str, &str, &str); 3] = [
    ("SyncAllWidths", "syncAllWidths", "Z"),
    ("Padding", "padding", "I"),
    ("CentersChildren", "centersChildren", "Z"),
];
pub(super) fn declare(f: &mut Definition) {
    f.interfaces.push("java/awt/LayoutManager".into());
    for (suffix, k, d) in PROPS {
        f.declare_field(PROTECTED, k, d);
        f.declare_method(PUBLIC | NATIVE, &format!("get{suffix}"), &format!("(){d}"));
        f.declare_method(PUBLIC | NATIVE, &format!("set{suffix}"), &format!("({d})V"));
    }
    f.declare_field(PRIVATE, "orientation", "I");
    f.declare_field(PRIVATE, "reverseButtons", "Z");
    f.declare_method(NATIVE, "<init>", "(ZIIZ)V");
    for (k, d) in [
        ("<init>", "(ZI)V"),
        (
            "addLayoutComponent",
            "(Ljava/lang/String;Ljava/awt/Component;)V",
        ),
        ("removeLayoutComponent", "(Ljava/awt/Component;)V"),
        ("layoutContainer", "(Ljava/awt/Container;)V"),
        ("minimumLayoutSize", SIZE),
        ("preferredLayoutSize", SIZE),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}

pub struct ButtonAreaLayout {
    pub sync: bool,
    pub padding: i32,
    pub centers: bool,
    pub orientation: i32,
    pub reverse: bool,
}
impl ButtonAreaLayout {
    /// The four entries for each child represent x, y, width and height.
    /// No child contributes to an empty pane's minimum size, even with insets.
    pub fn arrange(
        &self,
        children: &mut [[i32; 4]],
        width: i32,
        [left, top, right, bottom]: [i32; 4],
        rtl: bool,
    ) -> (i32, i32) {
        if children.is_empty() {
            return (0, 0);
        }
        let count = children.len() as i32;
        let mut max_width = 0;
        let mut max_height = 0;
        let mut total = 0i32;
        for &[_, _, w, h] in children.iter() {
            max_width = max_width.max(w);
            max_height = max_height.max(h);
            total = total.wrapping_add(w);
        }
        if self.sync {
            total = max_width.wrapping_mul(count);
        }
        total = total.wrapping_add((count - 1).wrapping_mul(self.padding));
        let orientation = match (self.orientation, rtl) {
            (2, true) => 4,
            (4, true) => 2,
            (v, _) => v,
        };
        let mut delta = 0;
        let mut x = match orientation {
            2 => left,
            4 => width.wrapping_sub(right).wrapping_sub(total),
            _ if self.centers || count < 2 => width.wrapping_sub(total) / 2,
            _ => {
                delta = width
                    .wrapping_sub(left)
                    .wrapping_sub(right)
                    .wrapping_sub(total)
                    / (count - 1);
                if self.sync {
                    delta = delta.wrapping_add(max_width);
                }
                left
            }
        };
        for i in 0..children.len() {
            let index = if rtl != self.reverse {
                children.len() - 1 - i
            } else {
                i
            };
            let child = &mut children[index];
            child[0] = x;
            child[1] = top;
            if self.sync {
                child[2] = max_width;
                child[3] = max_height;
            }
            x = x.wrapping_add(if delta != 0 {
                delta
            } else {
                child[2].wrapping_add(self.padding)
            });
        }
        (
            left.wrapping_add(right).wrapping_add(total),
            top.wrapping_add(bottom).wrapping_add(max_height),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn widths_and_direction() {
        let mut boxes = [[0, 0, 12, 8], [0, 0, 16, 5]];
        let layout = ButtonAreaLayout {
            sync: true,
            centers: true,
            padding: 4,
            orientation: 0,
            reverse: false,
        };
        assert_eq!(layout.arrange(&mut boxes, 80, [1, 2, 3, 4], true), (40, 14));
        assert_eq!(boxes, [[42, 2, 16, 8], [22, 2, 16, 8]]);
        assert_eq!(layout.arrange(&mut [], 80, [1, 2, 3, 4], false), (0, 0));
    }
}
