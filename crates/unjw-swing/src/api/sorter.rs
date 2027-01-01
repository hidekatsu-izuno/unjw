use super::*;
pub const SORTER: &str = "javax/swing/RowSorter";
pub const KEY: &str = "javax/swing/RowSorter$SortKey";
pub const ORDER: &str = "javax/swing/SortOrder";
pub const ORDER_TYPE: &str = "Ljavax/swing/SortOrder;";
pub const SORT_EVENT: &str = "javax/swing/event/RowSorterEvent";
pub const SORT_TYPE: &str = "javax/swing/event/RowSorterEvent$Type";
pub const TYPE_DESC: &str = "Ljavax/swing/event/RowSorterEvent$Type;";
pub const SORT_LISTENER: &str = "javax/swing/event/RowSorterListener";
pub const NOTIFY: &str = "(Ljavax/swing/event/RowSorterEvent;)V";
pub const SORT_INIT: &str = "(Ljavax/swing/RowSorter;Ljavax/swing/event/RowSorterEvent$Type;[I)V";
pub const ORDER_INIT: &str = "(Ljavax/swing/RowSorter;)V";
pub fn constants(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "javax/swing/plaf/nimbus/AbstractRegionPainter$PaintContext$CacheMode" => {
            &["NO_CACHING", "FIXED_SIZES", "NINE_SQUARE_SCALE"]
        }
        "javax/swing/internal/plaf/synth/Paint9Painter$PaintType" => {
            &["CENTER", "TILE", "PAINT9_STRETCH", "PAINT9_TILE"]
        }
        "javax/swing/plaf/nimbus/Effect$EffectType" => &["UNDER", "BLENDED", "OVER"],
        super::painting::SECTION => &["LEADING", "MIDDLE", "TRAILING"],
        super::default_views::KIND => &["KEYS", "ELEMENTS"],
        ORDER => &["ASCENDING", "DESCENDING", "UNSORTED"],
        SORT_TYPE => &["SORT_ORDER_CHANGED", "SORTED"],
        "javax/swing/RowFilter$ComparisonType" => &["BEFORE", "AFTER", "EQUAL", "NOT_EQUAL"],
        "javax/swing/DropMode" => &[
            "USE_SELECTION",
            "ON",
            "INSERT",
            "INSERT_ROWS",
            "INSERT_COLS",
            "ON_OR_INSERT",
            "ON_OR_INSERT_ROWS",
            "ON_OR_INSERT_COLS",
        ],
        "javax/swing/GroupLayout$Alignment" => &["LEADING", "TRAILING", "CENTER", "BASELINE"],
        "javax/swing/LayoutStyle$ComponentPlacement" => &["RELATED", "UNRELATED", "INDENT"],
        "javax/swing/JTable$PrintMode" => &["NORMAL", "FIT_WIDTH"],
        "javax/swing/SwingWorker$StateValue" => &["PENDING", "STARTED", "DONE"],
        "javax/swing/text/html/FormSubmitEvent$MethodType" => &["GET", "POST"],
        _ => return None,
    })
}
pub fn binding(name: &str) -> bool {
    matches!(name, SORTER | KEY | SORT_EVENT) || constants(name).is_some()
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    if let Some(names) = constants(name) {
        f.access |= ENUM | FINAL;
        f.super_class = Some("java/lang/Enum".into());
        f.signature = Some(format!("Ljava/lang/Enum<L{name};>;"));
        for k in names {
            f.declare_field(PUBLIC | FINAL | STATIC | ENUM, k, &format!("L{name};"));
        }
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(a | STATIC, "values", &format!("()[L{name};"));
        f.declare_method(
            a | STATIC,
            "valueOf",
            &format!("(Ljava/lang/String;)L{name};"),
        );
        return true;
    }
    match name {
        KEY => {
            f.declare_field(PRIVATE, "column", "I");
            f.declare_field(PRIVATE, "sortOrder", ORDER_TYPE);
            f.declare_method(a, "<init>", "(ILjavax/swing/SortOrder;)V");
            f.declare_method(a | FINAL, "getColumn", "()I");
            f.declare_method(a | FINAL, "getSortOrder", "()Ljavax/swing/SortOrder;");
            f.declare_method(a, "hashCode", "()I");
            f.declare_method(a, "equals", "(Ljava/lang/Object;)Z");
        }
        SORT_EVENT => {
            f.super_class = Some("java/util/EventObject".into());
            f.declare_field(PRIVATE, "type", TYPE_DESC);
            f.declare_field(PRIVATE, "oldViewToModel", "[I");
            f.declare_method(a | BRIDGE | SYNTHETIC, "getSource", "()Ljava/lang/Object;");
            for (k, d) in [
                ("<init>", ORDER_INIT),
                ("<init>", SORT_INIT),
                ("getSource", "()Ljavax/swing/RowSorter;"),
                ("getType", "()Ljavax/swing/event/RowSorterEvent$Type;"),
                ("getPreviousRowCount", "()I"),
                ("convertPreviousRowIndexToModel", "(I)I"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        SORT_LISTENER => {
            f.access |= INTERFACE | ABSTRACT;
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(PUBLIC | ABSTRACT, "sorterChanged", NOTIFY);
        }
        SORTER => {
            f.access |= ABSTRACT;
            f.signature = Some("<M:Ljava/lang/Object;>Ljava/lang/Object;".into());
            f.declare_field(
                PRIVATE,
                "listenerList",
                "Ljavax/swing/event/EventListenerList;",
            );
            f.declare_method(a, "<init>", "()V");
            for k in ["addRowSorterListener", "removeRowSorterListener"] {
                f.declare_method(a, k, "(Ljavax/swing/event/RowSorterListener;)V");
            }
            f.declare_method(PROTECTED | NATIVE, "fireSortOrderChanged", "()V");
            f.declare_method(PROTECTED | NATIVE, "fireRowSorterChanged", "([I)V");
            f.declare_method(NATIVE, "fireRowSorterChanged", NOTIFY);
            for (k, d) in [
                ("getModel", "()Ljava/lang/Object;"),
                ("toggleSortOrder", "(I)V"),
                ("convertRowIndexToModel", "(I)I"),
                ("convertRowIndexToView", "(I)I"),
                ("setSortKeys", "(Ljava/util/List;)V"),
                ("getSortKeys", "()Ljava/util/List;"),
                ("getViewRowCount", "()I"),
                ("getModelRowCount", "()I"),
                ("modelStructureChanged", "()V"),
                ("allRowsChanged", "()V"),
                ("rowsInserted", "(II)V"),
                ("rowsDeleted", "(II)V"),
                ("rowsUpdated", "(II)V"),
                ("rowsUpdated", "(III)V"),
            ] {
                f.declare_method(PUBLIC | ABSTRACT, k, d);
            }
        }
        _ => return false,
    }
    true
}
