use super::*;
pub const DEFAULT: &str = "javax/swing/DefaultRowSorter";
pub const WRAP: &str = "javax/swing/DefaultRowSorter$ModelWrapper";
pub const WD: &str = "Ljavax/swing/DefaultRowSorter$ModelWrapper;";
pub const TS: &str = "javax/swing/table/TableRowSorter";
pub const TW: &str = "javax/swing/table/UnjwTableWrapper";
pub const TM: &str = "javax/swing/table/TableModel";
pub const TD: &str = "Ljavax/swing/table/TableModel;";
pub const CONVERTER: &str = "javax/swing/table/TableStringConverter";
pub const CD: &str = "Ljavax/swing/table/TableStringConverter;";
pub const CONVERT: &str = "(Ljavax/swing/table/TableModel;II)Ljava/lang/String;";
pub const ITEM: &str = "javax/swing/UnjwRowEntry";
pub const NATURAL: &str = "javax/swing/table/UnjwNaturalOrder";
pub const CMP: &str = "java/util/Comparator";
pub const COMPARE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)I";
pub const GET_CMP: &str = "(I)Ljava/util/Comparator;";
pub const VALUE: &str = "(II)Ljava/lang/Object;";
pub const STRVAL: &str = "(II)Ljava/lang/String;";
pub const SET_WRAP: &str = "(Ljavax/swing/DefaultRowSorter$ModelWrapper;)V";
pub const GET_WRAP: &str = "()Ljavax/swing/DefaultRowSorter$ModelWrapper;";
pub const FD: &str = "Ljavax/swing/RowFilter;";
pub const LD: &str = "Ljava/util/List;";
pub const SET_KEYS: &str = "(Ljava/util/List;)V";
pub const KEY_ORDER: &str = "(Ljavax/swing/RowSorter$SortKey;)I";
pub const CTORS: &str = "(Ljavax/swing/table/TableModel;)V";
pub fn binding(name: &str) -> bool {
    matches!(name, DEFAULT | WRAP | TS | TW | ITEM | NATURAL | CONVERTER)
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match name {
        DEFAULT => {
            f.access |= ABSTRACT;
            f.super_class = Some(sorter::SORTER.into());
            f.signature = Some(
                "<M:Ljava/lang/Object;I:Ljava/lang/Object;>Ljavax/swing/RowSorter<TM;>;".into(),
            );
            for (k, d) in [
                ("wrapper", WD),
                ("filter", FD),
                ("keys", LD),
                ("limit", "I"),
                ("updates", "Z"),
                ("view", "[I"),
                ("inverse", "[I"),
                ("disabled", "[Z"),
                ("comparators", "[Ljava/util/Comparator;"),
                ("count", "I"),
            ] {
                f.declare_field(PRIVATE, k, d);
            }
            f.declare_method(p | FINAL, "setModelWrapper", SET_WRAP);
            f.declare_method(p | FINAL, "getModelWrapper", GET_WRAP);
            f.declare_method(a | FINAL, "getModel", "()Ljava/lang/Object;");
            f.declare_method(p, "useToString", "(I)Z");
            f.declare_method(PRIVATE | NATIVE, "keyOrder", KEY_ORDER);
            f.declare_method(PRIVATE | NATIVE, "getComparator0", GET_CMP);
            f.declare_method(PRIVATE | NATIVE, "sortExistingData", "()V");
            f.declare_method(PRIVATE | NATIVE, "checkColumn", "(I)V");
            for (k, d) in [
                ("<init>", "()V"),
                ("setSortable", "(IZ)V"),
                ("isSortable", "(I)Z"),
                ("setSortKeys", SET_KEYS),
                ("getSortKeys", "()Ljava/util/List;"),
                ("setMaxSortKeys", "(I)V"),
                ("getMaxSortKeys", "()I"),
                ("setSortsOnUpdates", "(Z)V"),
                ("getSortsOnUpdates", "()Z"),
                ("setRowFilter", "(Ljavax/swing/RowFilter;)V"),
                ("getRowFilter", "()Ljavax/swing/RowFilter;"),
                ("toggleSortOrder", "(I)V"),
                ("convertRowIndexToView", "(I)I"),
                ("convertRowIndexToModel", "(I)I"),
                ("sort", "()V"),
                ("setComparator", "(ILjava/util/Comparator;)V"),
                ("getComparator", GET_CMP),
                ("getViewRowCount", "()I"),
                ("getModelRowCount", "()I"),
                ("modelStructureChanged", "()V"),
                ("allRowsChanged", "()V"),
                ("rowsInserted", "(II)V"),
                ("rowsDeleted", "(II)V"),
                ("rowsUpdated", "(II)V"),
                ("rowsUpdated", "(III)V"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        WRAP | TW => {
            let api = if name == WRAP {
                f.access |= ABSTRACT;
                f.declare_method(p, "<init>", "()V");
                PUBLIC | ABSTRACT
            } else {
                f.access = FINAL;
                f.super_class = Some(WRAP.into());
                f.declare_field(0, "table", TD);
                f.declare_field(0, "owner", "Ljavax/swing/table/TableRowSorter;");
                a
            };
            for (k, d) in [
                ("getModel", "()Ljava/lang/Object;"),
                ("getColumnCount", "()I"),
                ("getRowCount", "()I"),
                ("getValueAt", VALUE),
                ("getIdentifier", "(I)Ljava/lang/Object;"),
            ] {
                f.declare_method(api, k, d);
            }
            f.declare_method(a, "getStringValueAt", STRVAL);
        }
        ITEM => {
            f.access = FINAL;
            f.super_class = Some(filter::ENTRY.into());
            f.declare_field(0, "wrapper", WD);
            f.declare_field(0, "row", "I");
            f.declare_field(0, "filter", FD);
            f.declare_field(0, "inverse", "[I");
            f.declare_method(NATIVE, "includeRow", "(I)Z");
            for (k, d) in [
                ("getModel", "()Ljava/lang/Object;"),
                ("getValueCount", "()I"),
                ("getValue", "(I)Ljava/lang/Object;"),
                ("getStringValue", "(I)Ljava/lang/String;"),
                ("getIdentifier", "()Ljava/lang/Object;"),
            ] {
                f.declare_method(a, k, d);
            }
        }
        TS => {
            f.super_class = Some(DEFAULT.into());
            f.signature=Some("<M::Ljavax/swing/table/TableModel;>Ljavax/swing/DefaultRowSorter<TM;Ljava/lang/Integer;>;".into());
            f.declare_field(PRIVATE, "converter", CD);
            f.declare_field(
                PRIVATE | STATIC | FINAL,
                "COMPARABLE_COMPARATOR",
                "Ljava/util/Comparator;",
            );
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            for (k, d) in [
                ("<init>", "()V"),
                ("<init>", CTORS),
                ("setModel", CTORS),
                (
                    "setStringConverter",
                    "(Ljavax/swing/table/TableStringConverter;)V",
                ),
                (
                    "getStringConverter",
                    "()Ljavax/swing/table/TableStringConverter;",
                ),
                ("getComparator", GET_CMP),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(p, "useToString", "(I)Z");
        }
        NATURAL => {
            f.access = FINAL;
            f.interfaces.push(CMP.into());
            f.declare_method(a, "compare", COMPARE);
        }
        CONVERTER => {
            f.access |= ABSTRACT;
            f.declare_method(p, "<init>", "()V");
            f.declare_method(PUBLIC | ABSTRACT, "toString", CONVERT);
        }
        _ => return false,
    }
    true
}
