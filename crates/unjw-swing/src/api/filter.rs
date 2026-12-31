use super::*;
pub const FILTER: &str = "javax/swing/RowFilter";
pub const ENTRY: &str = "javax/swing/RowFilter$Entry";
pub const PREDICATE: &str = "javax/swing/UnjwRowFilter";
pub const COMPARISON: &str = "javax/swing/RowFilter$ComparisonType";
pub const INCLUDE: &str = "(Ljavax/swing/RowFilter$Entry;)Z";
pub const APPLY: &str = "(Ljavax/swing/RowFilter$Entry;I)Z";
pub const NUMBER_COMPARE: &str = "(Ljava/lang/Number;Ljava/lang/Number;)I";
pub fn binding(name: &str) -> bool {
    matches!(name, FILTER | ENTRY | PREDICATE)
}
pub(super) fn declare(f: &mut Definition, name: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let api = PUBLIC | ABSTRACT;
    match name {
        FILTER => {
            f.access |= ABSTRACT;
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            f.declare_method(api, "include", INCLUDE);
            for (key, params) in [
                ("regexFilter", "Ljava/lang/String;[I"),
                (
                    "dateFilter",
                    "Ljavax/swing/RowFilter$ComparisonType;Ljava/util/Date;[I",
                ),
                (
                    "numberFilter",
                    "Ljavax/swing/RowFilter$ComparisonType;Ljava/lang/Number;[I",
                ),
                ("orFilter", "Ljava/lang/Iterable;"),
                ("andFilter", "Ljava/lang/Iterable;"),
                ("notFilter", "Ljavax/swing/RowFilter;"),
            ] {
                let flags = if params.ends_with("[I") { VARARGS } else { 0 };
                f.declare_method(
                    a | STATIC | flags,
                    key,
                    &format!("({params})Ljavax/swing/RowFilter;"),
                );
            }
        }
        ENTRY => {
            f.access |= ABSTRACT;
            f.declare_method(a, "<init>", "()V");
            f.declare_method(a, "getStringValue", "(I)Ljava/lang/String;");
            for (k, d) in [
                ("getModel", "()Ljava/lang/Object;"),
                ("getValueCount", "()I"),
                ("getIdentifier", "()Ljava/lang/Object;"),
                ("getValue", "(I)Ljava/lang/Object;"),
            ] {
                f.declare_method(api, k, d);
            }
        }
        PREDICATE => {
            f.access = FINAL;
            f.super_class = Some(FILTER.into());
            for (k, ty) in [
                ("kind", "I"),
                ("test", "I"),
                ("value", "Ljava/lang/Object;"),
                ("date", "J"),
                ("columns", "[I"),
            ] {
                f.declare_field(0, k, ty);
            }
            f.declare_method(a, "include", INCLUDE);
            f.declare_method(NATIVE, "matchesColumn", APPLY);
            f.declare_method(NATIVE | STATIC, "compareNumbers", NUMBER_COMPARE);
        }
        _ => return false,
    }
    true
}
