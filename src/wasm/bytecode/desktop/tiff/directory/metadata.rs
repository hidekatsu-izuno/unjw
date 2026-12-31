//! Native ImageIO TIFF metadata backed by a guest TIFFDirectory.
use super::*;
pub(super) mod standard_input;
const STANDARD: &str = "javax_imageio_1.0";
const META: Builtin = Builtin::Desktop(TiffMetadata);
pub(super) const PARSE: &str = "(Lorg/w3c/dom/Node;)Ljavax/imageio/plugins/tiff/TIFFDirectory;";
const MERGE: &str = "(Ljava/lang/String;Lorg/w3c/dom/Node;)V";

pub(super) fn wrap<R: Read + Seek>(dir: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([
        W::I32Const(1),
        literal(node::NATIVE, l),
        literal("com.sun.imageio.plugins.tiff.TIFFImageMetadataFormat", l),
    ]);
    for _ in 0..4 {
        c.push(W::RefNull(NULL_REF));
    }
    c.extend([W::LocalGet(dir), W::StructNew(l.builtin_instance(META))]);
}

pub(super) fn emit<R: Read + Seek>(
    op: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let meta = l.classes.load_builtin(META);
    let base = Builtin::by_name("javax/imageio/metadata/IIOMetadata").unwrap();
    let sets = l.classes.load(SET_ARRAY)?;
    if matches!(op, Method::ParseIfd) {
        return parse_ifd(class, sets, l, c);
    }
    if matches!(op, Method::Merge) {
        return merge(class, sets, l, c);
    }
    let reset = matches!(op, Method::Reset);
    let (dir, init) = collections::constructor(class, DIR, DIRECTORY_CTOR, l)?;
    if reset {
        c.extend([
            W::LocalGet(0),
            cast(meta),
            W::StructNewDefault(dir),
            W::LocalTee(1),
        ]);
        field(meta, 7, 0, c);
        c.extend([
            W::Call(virtual_call(DIR, "getTagSets", SETS, l)?),
            W::RefNull(NULL_REF),
            W::Call(init),
            W::LocalGet(1),
            put(meta, 7),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    nonnull(0, l, c);
    c.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(meta)),
        W::If(BlockType::Empty),
    ]);
    field(meta, 7, 0, c);
    c.extend([
        W::Return,
        W::End,
        literal(node::NATIVE, l),
        W::LocalSet(2),
        W::LocalGet(2),
        W::LocalGet(0),
        W::Call(virtual_call(
            base,
            "getNativeMetadataFormatName",
            STRING,
            l,
        )?),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            base,
            "getExtraMetadataFormatNames",
            "()[Ljava/lang/String;",
            l,
        )?),
        W::LocalTee(3),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    let strings = l.classes.load("[Ljava/lang/String;")?;
    array_loop(strings, 3, 4, c);
    c.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        cast(strings),
        W::LocalGet(4),
        W::ArrayGet(strings),
        W::Call(l.string_equals()),
        W::BrIf(3),
    ]);
    advance(4, c);
    c.extend([
        W::End,
        W::LocalGet(0),
        W::Call(virtual_call(
            base,
            "isStandardMetadataFormatSupported",
            "()Z",
            l,
        )?),
        W::I32Eqz,
    ]);
    reject(l, c);
    c.extend([
        literal(STANDARD, l),
        W::LocalSet(2),
        W::End,
        W::End,
        W::StructNewDefault(dir),
        W::LocalTee(1),
        W::Call(static_call(
            class,
            Builtin::Desktop(BaselineTiffTagSet),
            "getInstance",
            "()Ljavax/imageio/plugins/tiff/BaselineTIFFTagSet;",
            l,
        )?),
        W::ArrayNewFixed {
            array_type_index: sets,
            array_size: 1,
        },
        W::RefNull(NULL_REF),
        W::Call(init),
    ]);
    wrap(1, l, c);
    c.extend([
        W::LocalGet(2),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call(
            base,
            "getAsTree",
            "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::Call(virtual_call(META, "mergeTree", MERGE, l)?),
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

fn merge<R: Read + Seek>(
    class: u32,
    sets: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let dom = Builtin::by_name("org/w3c/dom/Node").unwrap();
    let name = virtual_call(dom, "getNodeName", STRING, l)?;
    let first = virtual_call(dom, "getFirstChild", "()Lorg/w3c/dom/Node;", l)?;
    nonnull(1, l, c);
    c.extend([
        literal(STANDARD, l),
        W::LocalGet(1),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    nonnull(2, l, c);
    c.extend([
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call(
            META,
            "mergeStandardTree",
            "(Lorg/w3c/dom/Node;)V",
            l,
        )?),
        W::Return,
        W::End,
    ]);
    c.extend([
        literal(node::NATIVE, l),
        W::LocalGet(1),
        W::Call(l.string_equals()),
        W::I32Eqz,
    ]);
    reject(l, c);
    nonnull(2, l, c);
    c.extend([
        W::LocalGet(2),
        W::Call(name),
        literal(node::NATIVE, l),
        W::Call(l.string_equals()),
        W::I32Eqz,
    ]);
    c.push(W::If(BlockType::Empty));
    tree_error(
        class,
        2,
        3,
        literal(&format!("Root must be {}", node::NATIVE), l),
        l,
        c,
    )?;
    c.push(W::End);
    // Resolve the whole tree before changing the receiver. A malformed
    // child must not leave the earlier fields in the destination.
    c.extend([
        W::LocalGet(2),
        W::Call(first),
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(3),
        W::Call(name),
        literal("TIFFIFD", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
        W::End,
        W::If(BlockType::Empty),
    ]);
    tree_error(
        class,
        2,
        4,
        literal(r#"Root must have "TIFFIFD" child"#, l),
        l,
        c,
    )?;
    c.extend([
        W::End,
        W::LocalGet(3),
        W::Call(static_call(class, META, "parseIFD", PARSE, l)?),
        W::LocalSet(3),
    ]);
    for (array, get, desc, add, arg) in [
        (
            sets,
            "getTagSets",
            SETS,
            "addTagSet",
            "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V",
        ),
        (
            l.classes.load(FIELD_ARRAY)?,
            "getTIFFFields",
            FIELDS,
            "addTIFFField",
            INSERT,
        ),
    ] {
        c.extend([
            W::LocalGet(3),
            W::Call(virtual_call(DIR, get, desc, l)?),
            W::LocalSet(4),
            W::I32Const(0),
            W::LocalSet(5),
        ]);
        array_loop(array, 4, 5, c);
        field(class, 7, 0, c);
        c.extend([
            W::LocalGet(4),
            cast(array),
            W::LocalGet(5),
            W::ArrayGet(array),
            W::Call(virtual_call(DIR, add, arg, l)?),
        ]);
        advance(5, c);
    }
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

// Use the Java constructor so getOffendingNode retains the caller's DOM identity.
pub(in crate::wasm::bytecode::desktop) fn tree_error<R: Read + Seek>(
    class: u32,
    node: u32,
    temp: u32,
    message: W<'static>,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let exception = Builtin::by_name("javax/imageio/metadata/IIOInvalidTreeException").unwrap();
    let (ty, init) = collections::constructor(
        class,
        exception,
        "(Ljava/lang/String;Lorg/w3c/dom/Node;)V",
        l,
    )?;
    c.extend([W::StructNewDefault(ty), W::LocalTee(temp), message]);
    c.extend([
        W::LocalGet(node),
        W::Call(init),
        W::LocalGet(temp),
        W::Throw(exceptions::TAG),
    ]);
    Ok(())
}

fn invalid_if<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    c.extend(exceptions::throw_new(l.exception(
        Builtin::by_name("javax/imageio/metadata/IIOInvalidTreeException").unwrap(),
    )));
    c.push(W::End);
}

// parseIFD(Node) locals. Each invocation keeps its own tag set list.
const DIRECTORY: u32 = 1;
const SETS_REF: u32 = 2;
const ITEM: u32 = 3;
const KEY: u32 = 4;
const SELECTED: u32 = 5;
const PARENT: u32 = 6;
const NESTED: u32 = 7;
const RESULT: u32 = 8;
const INDEX: u32 = 9;
const NUMBER: u32 = 10;

fn attribute<R: Read + Seek>(key: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let dom = Builtin::by_name("org/w3c/dom/Node").unwrap();
    let attrs = Builtin::by_name("org/w3c/dom/NamedNodeMap").unwrap();
    c.extend([
        W::LocalGet(ITEM),
        W::Call(virtual_call(
            dom,
            "getAttributes",
            "()Lorg/w3c/dom/NamedNodeMap;",
            l,
        )?),
        literal(key, l),
        W::Call(virtual_call(
            attrs,
            "getNamedItem",
            "(Ljava/lang/String;)Lorg/w3c/dom/Node;",
            l,
        )?),
        W::LocalTee(KEY),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(KEY),
        W::Call(virtual_call(dom, "getNodeValue", STRING, l)?),
        W::LocalSet(KEY),
        W::End,
    ]);
    Ok(())
}

fn parse_ifd<R: Read + Seek>(
    class: u32,
    sets: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let dom = Builtin::by_name("org/w3c/dom/Node").unwrap();
    let name = virtual_call(dom, "getNodeName", STRING, l)?;
    let first = virtual_call(dom, "getFirstChild", "()Lorg/w3c/dom/Node;", l)?;
    let next = virtual_call(dom, "getNextSibling", "()Lorg/w3c/dom/Node;", l)?;
    let int = static_call(class, INT, "parseInt", "(Ljava/lang/String;)I", l)?;
    let (dir, init) = collections::constructor(class, DIR, DIRECTORY_CTOR, l)?;
    c.extend([W::LocalGet(0), W::RefIsNull]);
    invalid_if(l, c);
    c.extend([
        W::LocalGet(0),
        W::LocalTee(ITEM),
        W::Call(name),
        literal("TIFFIFD", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
    ]);
    invalid_if(l, c);
    c.extend([
        W::StructNewDefault(dir),
        W::LocalTee(DIRECTORY),
        W::I32Const(0),
        W::ArrayNewDefault(sets),
        W::RefNull(NULL_REF),
        W::Call(init),
    ]);
    attribute("tagSets", l, c)?;
    tag_sets(class, l, c)?;
    c.extend([
        W::LocalGet(DIRECTORY),
        W::Call(virtual_call(DIR, "getTagSets", SETS, l)?),
        W::LocalSet(SETS_REF),
        W::LocalGet(0),
        W::Call(first),
        W::LocalSet(ITEM),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ITEM),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(ITEM),
        W::Call(name),
        literal("TIFFIFD", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(ITEM),
        W::Call(static_call(class, META, "parseIFD", PARSE, l)?),
        W::LocalSet(NESTED),
    ]);
    attribute("parentTagName", l, c)?;
    c.extend([W::LocalGet(KEY), W::RefIsNull, W::If(BlockType::Empty)]);
    attribute("parentTagNumber", l, c)?;
    c.extend([
        W::RefNull(NULL_REF),
        W::LocalSet(PARENT),
        W::LocalGet(KEY),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(DIRECTORY),
        W::LocalGet(KEY),
        W::Call(static_call(
            class,
            INT,
            "parseUnsignedInt",
            "(Ljava/lang/String;)I",
            l,
        )?),
        W::Call(virtual_call(
            DIR,
            "getTag",
            "(I)Ljavax/imageio/plugins/tiff/TIFFTag;",
            l,
        )?),
        W::LocalSet(PARENT),
        W::End,
        W::Else,
    ]);
    find_tag(true, sets, l, c)?;
    c.push(W::End);
    let (tag, tag_init) = collections::constructor(class, TAG, "(Ljava/lang/String;II)V", l)?;
    let (pointer, pointer_init) = collections::constructor(
        class,
        FIELD,
        "(Ljavax/imageio/plugins/tiff/TIFFTag;IJLjavax/imageio/plugins/tiff/TIFFDirectory;)V",
        l,
    )?;
    c.extend([
        W::LocalGet(PARENT),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(tag),
        W::LocalTee(PARENT),
        literal("UnknownTag", l),
        W::I32Const(0),
        W::I32Const(16),
        W::Call(tag_init),
        W::End,
        W::StructNewDefault(pointer),
        W::LocalTee(RESULT),
        W::LocalGet(PARENT),
        W::I32Const(13),
        W::I32Const(4),
        W::LocalGet(PARENT),
        W::I32Const(13),
        W::Call(virtual_call(TAG, "isDataTypeOK", "(I)Z", l)?),
        W::Select,
        W::I64Const(1),
        W::LocalGet(NESTED),
        W::Call(pointer_init),
        W::Else,
        W::LocalGet(ITEM),
        W::Call(name),
        W::LocalTee(KEY),
        literal("TIFFField", l),
        W::Call(l.string_equals()),
        W::I32Eqz,
    ]);
    c.push(W::If(BlockType::Empty));
    c.extend([
        literal(r#"Expected either "TIFFIFD" or "TIFFField" node, got "#, l),
        W::LocalGet(KEY),
        W::Call(l.concatenate_strings(2)),
        W::LocalSet(KEY),
    ]);
    tree_error(class, ITEM, RESULT, W::LocalGet(KEY), l, c)?;
    c.push(W::End);
    attribute("number", l, c)?;
    c.extend([W::LocalGet(KEY), W::Call(int), W::LocalSet(NUMBER)]);
    find_tag(false, sets, l, c)?;
    c.extend([W::LocalGet(SELECTED),W::LocalGet(ITEM),
        W::Call(static_call(class,FIELD,"createFromMetadataNode","(Ljavax/imageio/plugins/tiff/TIFFTagSet;Lorg/w3c/dom/Node;)Ljavax/imageio/plugins/tiff/TIFFField;",l)?),
        W::LocalSet(RESULT),W::End,W::LocalGet(DIRECTORY),W::LocalGet(RESULT),W::Call(virtual_call(DIR,"addTIFFField",INSERT,l)?),
        W::LocalGet(ITEM),W::Call(next),W::LocalSet(ITEM),W::Br(0),W::End,W::End,W::LocalGet(DIRECTORY)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}

fn find_tag<R: Read + Seek>(
    by_name: bool,
    sets: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (key, desc) = if by_name {
        (
            KEY,
            "(Ljava/lang/String;)Ljavax/imageio/plugins/tiff/TIFFTag;",
        )
    } else {
        (NUMBER, "(I)Ljavax/imageio/plugins/tiff/TIFFTag;")
    };
    c.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::RefNull(NULL_REF),
        W::LocalSet(SELECTED),
        W::RefNull(NULL_REF),
        W::LocalSet(PARENT),
    ]);
    array_loop(sets, SETS_REF, INDEX, c);
    c.extend([
        W::LocalGet(SETS_REF),
        cast(sets),
        W::LocalGet(INDEX),
        W::ArrayGet(sets),
        W::LocalTee(SELECTED),
        W::LocalGet(key),
        W::Call(virtual_call(SET, "getTag", desc, l)?),
        W::LocalTee(PARENT),
        W::RefIsNull,
        W::I32Eqz,
        W::BrIf(1),
    ]);
    advance(INDEX, c);
    Ok(())
}

fn tag_sets<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let tokens = Builtin::Collections(C::StringTokenizer);
    let (ty, init) =
        collections::constructor(class, tokens, "(Ljava/lang/String;Ljava/lang/String;)V", l)?;
    c.extend([
        W::LocalGet(KEY),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::StructNewDefault(ty),
        W::LocalTee(SELECTED),
        W::LocalGet(KEY),
        literal(",", l),
        W::Call(init),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(SELECTED),
        W::Call(virtual_call(tokens, "hasMoreTokens", "()Z", l)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(SELECTED),
        W::Call(virtual_call(tokens, "nextToken", STRING, l)?),
        W::LocalSet(KEY),
    ]);
    let add = virtual_call(
        DIR,
        "addTagSet",
        "(Ljavax/imageio/plugins/tiff/TIFFTagSet;)V",
        l,
    )?;
    for set in [
        BaselineTiffTagSet,
        ExifParentTiffTagSet,
        ExifTiffTagSet,
        ExifGpsTagSet,
        ExifInteroperabilityTagSet,
        FaxTiffTagSet,
        GeoTiffTagSet,
    ] {
        c.extend([
            W::LocalGet(KEY),
            literal(&set.name().replace('/', "."), l),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
            W::LocalGet(DIRECTORY),
            W::Call(static_call(
                class,
                Builtin::Desktop(set),
                "getInstance",
                &format!("()L{};", set.name()),
                l,
            )?),
            W::Call(add),
            W::Br(1),
            W::End,
        ]);
    }
    // Only the seven platform factories above can succeed. Resolve other
    // names without initializing classes, using the metadata's bootstrap loader.
    // Distinguish an unrelated class from a missing class or missing factory.
    c.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(KEY),
        literal(&SET.name().replace('/', "."), l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::NoSuchMethodException),
        W::RefNull(NULL_REF),
        literal("javax.imageio.plugins.tiff.TIFFTagSet.getInstance()", l),
        true,
    ));
    c.extend([W::LocalSet(RESULT), W::Br(1), W::End]);
    // Avoid pulling generic class loading and reflection into the app Wasm.
    c.extend(crate::wasm::bytecode::standard::text(
        KEY,
        l.runtime_string(),
        l.classes.load("[C")?,
    ));
    c.extend([
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(crate::wasm::archive_runtime::Import::PlatformClassExists)),
        W::If(BlockType::Empty),
    ]);
    tree_error(
        class,
        0,
        RESULT,
        literal("TagSets in IFD must be subset of TIFFTagSet class", l),
        l,
        c,
    )?;
    c.extend([
        W::End,
        W::LocalGet(KEY),
        W::I32Const(46),
        W::I32Const(47),
        W::Call(virtual_call(
            Builtin::String,
            "replace",
            "(CC)Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(KEY),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::ClassNotFoundException),
        W::RefNull(NULL_REF),
        W::LocalGet(KEY),
        true,
    ));
    c.extend([
        W::LocalSet(RESULT),
        W::End,
        W::LocalGet(RESULT),
        W::Call(virtual_call(Builtin::Throwable, "toString", STRING, l)?),
        W::LocalSet(KEY),
    ]);
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::RuntimeException),
        W::LocalGet(RESULT),
        W::LocalGet(KEY),
        true,
    ));
    c.push(W::Throw(exceptions::TAG));
    c.extend([W::End, W::End, W::End]);
    Ok(())
}
