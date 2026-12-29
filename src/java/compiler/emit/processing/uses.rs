//! AnnotationMirror and the invocation handler backing getAnnotation.
use super::*;
const EXEC: &str = "javax/lang/model/element/ExecutableElement";
const METHOD: &str = "UnjwExecutable";
const KIND_ELEMENT: &str = "javax/lang/model/element/ElementKind";
const VALUE_IFACE: &str = "javax/lang/model/element/AnnotationValue";
const CLASS: &str = "java/lang/Class";
const CLASSES: &str = "[Ljava/lang/Class;";
const METHODS: &str = "[Ljava/lang/reflect/Method;";
const REFLECTION: &str = "java/lang/reflect/Method";
const PROXY: &str = "java/lang/reflect/Proxy";
const HANDLER: &str = "java/lang/reflect/InvocationHandler";
const OBJECTS: &str = "[Ljava/lang/Object;";
const LINKED: &str = "java/util/LinkedHashMap";
const BOOLEAN: &str = "java/lang/Boolean";

pub(super) fn annotation() -> Result<Vec<u8>> {
    let mut b = Binding::new(USE, OBJ);
    b.implement(ANNOTATION_MIRROR);
    b.implement(HANDLER);
    b.field(0, "type", DECL);
    b.field(0, "root", USE);
    b.generic_field("values", MAP, &format!("L{EXEC};L{VALUE_IFACE};"));
    for name in ["prefix", "location", "symbolLocation"] {
        b.field(0, name, STR);
    }
    b.field(0, "positions", MAP);
    b.field(0, "mandated", "Z");
    b.method(PUBLIC, "<init>", &[DECL, STRINGS], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(2)?;
        m.null()?;
        m.init(USE, &[DECL, STRINGS, VALUE])?;
        m.ret("V")
    })?;
    b.method(0, "<init>", &[DECL, STRINGS, VALUE], "V", init)?;
    b.method(0, "enter", &[STR, VALUE], "V", enter)?;
    b.method(0, "member", &[STR], EXEC, member)?;
    let declared = "javax/lang/model/type/DeclaredType";
    b.method(PUBLIC, "getAnnotationType", &[], declared, |m| {
        m.get("type", DECL)?;
        m.call(DECL, "asType", &[], TYPE)?;
        m.cast(declared)?;
        m.ret(declared)
    })?;
    b.method(PUBLIC, "getElementValues", &[], MAP, |m| {
        m.get("values", MAP)?;
        m.static_call(COLLECTIONS, "unmodifiableMap", &[MAP], MAP)?;
        m.ret(MAP)
    })?;
    b.return_signature(MAP, &format!("+L{EXEC};+L{VALUE_IFACE};"));
    b.method(PUBLIC, "toString", &[], STR, render)?;
    b.method(0, "instance", &[CLASS], OBJ, |m| {
        let loader = "java/lang/ClassLoader";
        m.load(1)?;
        m.call(CLASS, "getClassLoader", &[], loader)?;
        m.integer(1)?;
        m.new_array(CLASS)?;
        m.op(0x59, 1, 2)?;
        m.integer(0)?;
        m.load(1)?;
        m.op(0x53, 3, 0)?;
        m.load(0)?;
        m.static_call(PROXY, "newProxyInstance", &[loader, CLASSES, HANDLER], OBJ)?;
        m.ret(OBJ)
    })?;
    b.method(0, "comparableValue", &[VALUE, CLASS], OBJ, comparable)?;
    b.method(0, "members", &[CLASS], MAP, members)?;
    b.method(0, "valueFor", &[MAP, STR], VALUE, value_for)?;
    b.method(0, "annotationHash", &[CLASS], OBJ, hash)?;
    b.method(0, "annotationEquals", &[OBJ, CLASS, OBJ], OBJ, equal)?;
    b.method(PUBLIC, "invoke", &[OBJ, REFLECTION, OBJECTS], OBJ, invoke)?;
    b.finish(25)
}
fn init(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.init(OBJ, &[])?;
    m.load(0)?;
    m.load(1)?;
    m.put("type", DECL)?;
    m.load(0)?;
    m.load(0)?;
    m.put("root", USE)?;
    m.initialize("values", MAP, LINKED)?;
    m.load(0)?;
    m.literal("")?;
    m.put("prefix", STR)?;
    m.load(3)?;
    let direct = m.branch(NULL)?;
    m.load(3)?;
    m.read_from(VALUE, "owner", USE)?;
    let detached = m.branch(NULL)?;
    for (field, ty) in [("root", USE), ("positions", MAP)] {
        m.load(0)?;
        m.load(3)?;
        m.read_from(VALUE, "owner", USE)?;
        m.read(field, ty)?;
        m.put(field, ty)?;
    }
    m.load(0)?;
    m.load(3)?;
    m.read_from(VALUE, "location", STR)?;
    m.put("location", STR)?;
    m.load(0)?;
    m.load(3)?;
    m.read_from(VALUE, "path", STR)?;
    m.static_call(STR, "valueOf", &[OBJ], STR)?;
    m.append(".")?;
    m.put("prefix", STR)?;
    m.join(&[direct, detached])?;
    m.integer(1)?;
    m.store(4, "I")?;
    let start = m.loop_start()?;
    m.load(4)?;
    m.load(2)?;
    m.op(0xbe, 1, 1)?;
    let done = m.branch(0xa2)?;
    m.load(0)?;
    m.load(2)?;
    m.load(4)?;
    m.op(0x32, 2, 1)?;
    m.load(3)?;
    m.call(USE, "enter", &[STR, VALUE], "V")?;
    m.load(4)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.store(4, "I")?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.ret("V")
}
fn enter(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.integer('=' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(3, "I")?;
    m.load(1)?;
    m.integer(0)?;
    m.load(3)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(4, STR)?;
    m.load(1)?;
    m.load(3)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(5, STR)?;
    m.load(2)?;
    let nested = m.branch(NONNULL)?;
    m.load(5)?;
    m.static_call(MODEL, "decode", &[STR], STR)?;
    m.store(5, STR)?;
    m.join(&[nested])?;
    for (key, field) in [
        ("@written", ""),
        ("@symbol", "symbolLocation"),
        ("@", "location"),
    ] {
        m.load(4)?;
        m.equals(key)?;
        let next = m.branch(FALSE)?;
        if !field.is_empty() {
            m.load(0)?;
            m.load(5)?;
            m.put(field, STR)?;
        }
        m.ret("V")?;
        m.join(&[next])?;
    }
    m.load(4)?;
    m.literal("@value.")?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    let regular = m.branch(FALSE)?;
    m.get("positions", MAP)?;
    let present = m.branch(NONNULL)?;
    m.initialize("positions", MAP, "java/util/HashMap")?;
    m.join(&[present])?;
    m.get("positions", MAP)?;
    m.load(4)?;
    m.substring(7)?;
    m.load(5)?;
    put(m)?;
    m.ret("V")?;
    m.join(&[regular])?;
    m.load(0)?;
    m.load(4)?;
    m.call(USE, "member", &[STR], EXEC)?;
    m.store(6, EXEC)?;
    m.get("values", MAP)?;
    m.load(6)?;
    m.new_object(VALUE)?;
    m.load(6)?;
    m.cast(NODE)?;
    m.load(5)?;
    m.init(VALUE, &[NODE, STR])?;
    m.load(0)?;
    m.get("prefix", STR)?;
    m.load(4)?;
    m.concat()?;
    m.call(VALUE, "at", &[USE, STR], VALUE)?;
    put(m)?;
    m.ret("V")
}
fn put(m: &mut Method) -> Result<()> {
    m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
    m.pop()
}
fn member(m: &mut Method) -> Result<()> {
    m.null()?;
    m.store(2, ELEMENT)?;
    m.get("type", DECL)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(3, |m| {
        m.next(3)?;
        m.cast(ELEMENT)?;
        m.store(2, ELEMENT)?;
        m.load(2)?;
        m.instance(EXEC)?;
        let other = m.branch(FALSE)?;
        m.load(2)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.load(1)?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let next = m.branch(FALSE)?;
        m.load(2)?;
        m.cast(EXEC)?;
        m.ret(EXEC)?;
        m.join(&[other, next])
    })?;
    m.new_object(METHOD)?;
    m.get("type", DECL)?;
    m.constant(KIND_ELEMENT, "METHOD")?;
    m.load(1)?;
    m.literal("java.lang.Object")?;
    m.init(METHOD, &[NODE, KIND_ELEMENT, STR, STR])?;
    m.ret(EXEC)
}
fn render(m: &mut Method) -> Result<()> {
    const JOIN: &str = "java/util/StringJoiner";
    m.literal("@")?;
    m.get("type", DECL)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    m.store(1, STR)?;
    m.get("values", MAP)?;
    m.interface(MAP, "isEmpty", &[], "Z")?;
    let nonempty = m.branch(FALSE)?;
    m.load(1)?;
    m.ret(STR)?;
    m.join(&[nonempty])?;
    m.new_object(JOIN)?;
    m.literal(", ")?;
    m.load(1)?;
    m.append("(")?;
    m.literal(")")?;
    m.init(JOIN, &[SEQ, SEQ, SEQ])?;
    m.store(2, JOIN)?;
    m.null()?;
    m.store(3, EXEC)?;
    m.null()?;
    m.store(4, STR)?;
    m.get("values", MAP)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(EXEC)?;
        m.store(3, EXEC)?;
        m.load(3)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.store(4, STR)?;
        m.get("values", MAP)?;
        m.interface(MAP, "size", &[], "I")?;
        m.integer(1)?;
        let named = m.branch(0xa0)?;
        m.load(4)?;
        m.equals("value")?;
        let explicit = m.branch(FALSE)?;
        m.literal("")?;
        m.store(4, STR)?;
        let ready = m.branch(0xa7)?;
        m.join(&[named, explicit])?;
        m.load(4)?;
        m.append("=")?;
        m.store(4, STR)?;
        m.join(&[ready])?;
        m.load(2)?;
        m.load(4)?;
        m.get("values", MAP)?;
        m.load(3)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.text()?;
        m.concat()?;
        m.call(JOIN, "add", &[SEQ], JOIN)?;
        m.pop()
    })?;
    m.load(2)?;
    m.text()?;
    m.ret(STR)
}
// Class-valued members cannot be invoked during comparison. Compare the
// mirrors recursively and include defaulted members.
fn comparable(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.call(VALUE, "getValue", &[], OBJ)?;
    m.store(3, OBJ)?;
    m.load(3)?;
    m.instance(TYPE)?;
    let other = m.branch(FALSE)?;
    m.load(3)?;
    m.text()?;
    m.ret(OBJ)?;
    m.join(&[other])?;
    m.load(3)?;
    m.instance(LIST)?;
    let array = m.branch(TRUE)?;
    m.load(1)?;
    m.load(2)?;
    m.call(VALUE, "proxyValue", &[CLASS], OBJ)?;
    m.ret(OBJ)?;
    m.join(&[array])?;
    m.create(ARRAY_LIST)?;
    m.store(4, LIST)?;
    m.load(3)?;
    m.cast(LIST)?;
    m.for_each(5, |m| {
        m.load(4)?;
        m.load(0)?;
        m.next(5)?;
        m.cast(VALUE)?;
        m.load(2)?;
        m.call(CLASS, "getComponentType", &[], CLASS)?;
        m.call(USE, "comparableValue", &[VALUE, CLASS], OBJ)?;
        m.change(LIST, "add")
    })?;
    m.load(4)?;
    m.ret(OBJ)
}
fn defaults(m: &mut Method) -> Result<()> {
    m.get("type", DECL)?;
    m.read_from(NODE, "model", MODEL)?;
    m.load(0)?;
    m.call(
        MODEL,
        "getElementValuesWithDefaults",
        &[ANNOTATION_MIRROR],
        MAP,
    )
}
fn value_for(m: &mut Method) -> Result<()> {
    m.null()?;
    m.store(3, EXEC)?;
    m.load(1)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(EXEC)?;
        m.store(3, EXEC)?;
        m.load(3)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.load(2)?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let next = m.branch(FALSE)?;
        m.load(1)?;
        m.load(3)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(VALUE)?;
        m.ret(VALUE)?;
        m.join(&[next])
    })?;
    m.null()?;
    m.ret(VALUE)
}
fn members(m: &mut Method) -> Result<()> {
    m.create(LINKED)?;
    m.store(2, MAP)?;
    defaults(m)?;
    m.store(3, MAP)?;
    for (i, ty) in [(4, REFLECTION), (5, STR), (6, VALUE)] {
        m.null()?;
        m.store(i, ty)?;
    }
    m.load(1)?;
    m.call(CLASS, "getDeclaredMethods", &[], METHODS)?;
    m.static_call("java/util/Arrays", "asList", &[OBJECTS], LIST)?;
    m.for_each(7, |m| {
        m.next(7)?;
        m.cast(REFLECTION)?;
        m.store(4, REFLECTION)?;
        m.load(4)?;
        m.call(REFLECTION, "getName", &[], STR)?;
        m.store(5, STR)?;
        m.load(0)?;
        m.load(3)?;
        m.load(5)?;
        m.call(USE, "valueFor", &[MAP, STR], VALUE)?;
        m.store(6, VALUE)?;
        m.load(6)?;
        let absent = m.branch(NULL)?;
        m.load(2)?;
        m.load(5)?;
        m.load(0)?;
        m.load(6)?;
        m.load(4)?;
        m.call(REFLECTION, "getReturnType", &[], CLASS)?;
        m.call(USE, "comparableValue", &[VALUE, CLASS], OBJ)?;
        put(m)?;
        m.join(&[absent])
    })?;
    m.load(2)?;
    m.ret(MAP)
}
fn hash(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.load(1)?;
    m.call(USE, "members", &[CLASS], MAP)?;
    m.store(2, MAP)?;
    m.integer(0)?;
    m.store(3, "I")?;
    m.null()?;
    m.store(4, STR)?;
    m.load(2)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(STR)?;
        m.store(4, STR)?;
        m.load(3)?;
        m.integer(127)?;
        m.load(4)?;
        m.call(STR, "hashCode", &[], "I")?;
        m.op(0x68, 2, 1)?;
        m.load(2)?;
        m.load(4)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.call(OBJ, "hashCode", &[], "I")?;
        m.op(0x82, 2, 1)?;
        m.op(0x60, 2, 1)?;
        m.store(3, "I")
    })?;
    m.load(3)?;
    m.static_call("java/lang/Integer", "valueOf", &["I"], "java/lang/Integer")?;
    m.ret(OBJ)
}
fn equal(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.load(3)?;
    let different = m.branch(DIFFERENT)?;
    m.constant(BOOLEAN, "TRUE")?;
    m.ret(OBJ)?;
    m.join(&[different])?;
    m.null()?;
    m.store(4, HANDLER)?;
    m.load(2)?;
    m.load(3)?;
    m.call(CLASS, "isInstance", &[OBJ], "Z")?;
    let wrong = m.branch(FALSE)?;
    m.load(3)?;
    m.call(OBJ, "getClass", &[], CLASS)?;
    m.static_call(PROXY, "isProxyClass", &[CLASS], "Z")?;
    let direct = m.branch(FALSE)?;
    m.load(3)?;
    m.static_call(PROXY, "getInvocationHandler", &[OBJ], HANDLER)?;
    m.store(4, HANDLER)?;
    m.load(4)?;
    m.instance(USE)?;
    let foreign = m.branch(FALSE)?;
    m.load(0)?;
    m.load(2)?;
    m.call(USE, "members", &[CLASS], MAP)?;
    m.load(4)?;
    m.cast(USE)?;
    m.load(2)?;
    m.call(USE, "members", &[CLASS], MAP)?;
    m.interface(MAP, "equals", &[OBJ], "Z")?;
    m.static_call(BOOLEAN, "valueOf", &["Z"], BOOLEAN)?;
    m.ret(OBJ)?;
    m.join(&[wrong, direct, foreign])?;
    m.constant(BOOLEAN, "FALSE")?;
    m.ret(OBJ)
}
fn annotation_class(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.call(OBJ, "getClass", &[], CLASS)?;
    m.call(CLASS, "getInterfaces", &[], CLASSES)?;
    m.integer(0)?;
    m.op(0x32, 2, 1)
}
fn invoke(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.call(REFLECTION, "getName", &[], STR)?;
    m.store(4, STR)?;
    for name in ["annotationType", "toString", "hashCode", "equals"] {
        m.load(4)?;
        m.equals(name)?;
        let next = m.branch(FALSE)?;
        match name {
            "annotationType" => annotation_class(m)?,
            "toString" => {
                m.load(0)?;
                m.call(USE, "toString", &[], STR)?;
            }
            "hashCode" => {
                m.load(0)?;
                annotation_class(m)?;
                m.call(USE, "annotationHash", &[CLASS], OBJ)?;
            }
            _ => {
                m.load(0)?;
                m.load(1)?;
                annotation_class(m)?;
                m.load(3)?;
                m.integer(0)?;
                m.op(0x32, 2, 1)?;
                m.call(USE, "annotationEquals", &[OBJ, CLASS, OBJ], OBJ)?;
            }
        }
        m.ret(OBJ)?;
        m.join(&[next])?;
    }
    m.load(0)?;
    defaults(m)?;
    m.load(4)?;
    m.call(USE, "valueFor", &[MAP, STR], VALUE)?;
    m.store(5, VALUE)?;
    m.load(5)?;
    let missing = m.branch(NULL)?;
    m.load(5)?;
    m.load(2)?;
    m.call(REFLECTION, "getReturnType", &[], CLASS)?;
    m.call(VALUE, "proxyValue", &[CLASS], OBJ)?;
    m.ret(OBJ)?;
    m.join(&[missing])?;
    m.load(2)?;
    m.call(REFLECTION, "getDefaultValue", &[], OBJ)?;
    m.ret(OBJ)
}
