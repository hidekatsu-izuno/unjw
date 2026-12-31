use super::*;
pub(crate) const SPINNER_DATE: &str = "javax/swing/SpinnerDateModel";
pub(crate) const DATE_INIT: &str =
    "(Ljava/util/Date;Ljava/lang/Comparable;Ljava/lang/Comparable;I)V";
pub(crate) const DATE_FIELDS: [(&str, &str); 4] = [
    ("value", "Ljava/util/Calendar;"),
    ("start", "Ljava/lang/Comparable;"),
    ("end", "Ljava/lang/Comparable;"),
    ("calendarField", "I"),
];
pub(super) fn declare(f: &mut ClassFile) {
    f.super_class = Some(ABSTRACT_SPINNER.into());
    f.interfaces.push("java/io/Serializable".into());
    let a = PUBLIC | NATIVE;
    for (name, desc) in DATE_FIELDS {
        f.declare_field(PRIVATE, name, desc);
    }
    for desc in ["()V", DATE_INIT] {
        f.declare_method(a, "<init>", desc);
    }
    for (key, desc) in [
        ("Start", "Ljava/lang/Comparable;"),
        ("End", "Ljava/lang/Comparable;"),
        ("CalendarField", "I"),
        ("Value", "Ljava/lang/Object;"),
    ] {
        f.declare_method(a, &format!("get{key}"), &format!("(){desc}"));
        f.declare_method(a, &format!("set{key}"), &format!("({desc})V"));
    }
    f.declare_method(a, "getDate", "()Ljava/util/Date;");
    for key in ["getNextValue", "getPreviousValue"] {
        f.declare_method(a, key, "()Ljava/lang/Object;");
    }
}
