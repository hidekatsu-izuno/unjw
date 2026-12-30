//! Scan visible declarations once while linking the validation entry point.
//! No reflective field lookup or runtime annotation parsing on the hot path.
use super::*;
use crate::java::classfile::{AnnotationValue as A, MethodRef, PRIVATE, RuntimeAnnotation, SYNTHETIC};

pub(super) const RESULT: u32 = 24;
pub(super) const CURRENT: u32 = 8;
pub(super) const TEMP: u32 = 9;
const MATCHED: u32 = 10;
pub(super) const INDEX: u32 = 11;
const READ: u32 = 12;
pub(super) const ROOT: u32 = 13;
pub(super) const ROOT_TYPE: u32 = 14;
pub(super) const VALID: &str = "Ljakarta/validation/Valid;";
pub(super) const CONVERT: &str = "Ljakarta/validation/groups/ConvertGroup;";
pub(super) const CONVERT_LIST: &str = "Ljakarta/validation/groups/ConvertGroup$List;";
pub(super) const DEFAULT_GROUP: &str = "jakarta/validation/groups/Default";
pub(super) const PREFIX: &str = "Ljakarta/validation/constraints/";

pub(super) mod info;
pub(super) mod mappings;
mod traversal;

// A configured factory and one ignoring XML may be live simultaneously.
// Only beans named in a mapping document need a runtime choice.
pub(super) fn select_mapping<R: Read + Seek>(
    mapped: Option<bool>,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let Some(enabled) = mapped else { return Ok(()) };
    mapping_flag(name, B(Engine), l, c)?;
    if !enabled {
        c.push(W::I32Eqz);
    }
    c.push(W::I32And);
    Ok(())
}

// Both the engine and its descriptor keep the originating factory at slot 6.
pub(super) fn mapping_flag<R: Read + Seek>(
    name: &str,
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let slot = mappings::catalog(l)?.positions.get(name).copied();
    factory_flag(slot, source, l, c)
}

// Retain only the mask and lazy descriptor caches, not the factory.
pub(super) fn uses_descriptor_context<R: Read + Seek>(l: &mut Linker<R>) -> Result<bool> {
    let catalog = mappings::catalog(l)?;
    Ok(catalog.definition_defaults.len() > 1 || catalog.bound_bytes > 0)
}

pub(super) fn descriptor_context<R: Read + Seek>(
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if uses_descriptor_context(l)? {
        let factory = l.builtin_instance(B(BuiltinFactory));
        field(l.builtin_instance(source), 6, 0, c);
        c.extend([
            cast(factory),
            W::StructGet {
                struct_type_index: factory,
                field_index: 11,
            },
        ]);
    } else {
        c.push(W::RefNull(NULL_REF));
    }
    Ok(())
}

// The context is null for an unmodified factory. The native XML parser
// appends little-endian bounds to the selection array only for addMapping.
pub(super) fn xml_integer<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let bytes = l.classes.load("[B")?;
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(EMPTY),
        W::LocalGet(2),
        W::Return,
        W::End,
        W::LocalGet(0),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalSet(3),
    ]);
    for i in 0..4 {
        c.extend([
            W::LocalGet(3),
            cast(bytes),
            W::LocalGet(1),
            W::I32Const(i),
            W::I32Add,
            W::ArrayGetU(bytes),
        ]);
        if i != 0 {
            c.extend([W::I32Const(i * 8), W::I32Shl, W::I32Or]);
        }
    }
    Ok(vec![PAYLOAD])
}

// A text slot stores a UTF-8 range in the factory mask. Read the original
// decimal spelling or regular expression without normalization.
pub(super) fn xml_text<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let (string, init) =
        collections::constructor(0, Builtin::String, "([BIILjava/lang/String;)V", l)?;
    let read = descriptor_call("unjwXmlInteger", XML_INTEGER, l)?;
    c.extend([
        W::LocalGet(0),
        W::RefIsNull,
        W::If(EMPTY),
        W::LocalGet(2),
        W::Return,
        W::End,
        W::StructNewDefault(string),
        W::LocalTee(3),
        W::LocalGet(0),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(0),
        W::Call(read),
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(4),
        W::I32Add,
        W::I32Const(0),
        W::Call(read),
        W::I32Const(i32::MAX),
        W::I32And,
        W::Call(concat::word("UTF-8", l)),
        W::Call(init),
        W::LocalGet(3),
    ]);
    Ok(vec![PAYLOAD])
}

// The high bit of a decimal's byte length means an exclusive limit.
// As for the numeric readers, a null context uses the linked default.
pub(super) fn inclusive_value<R: Read + Seek>(
    offset: i32,
    default: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    integer_value(offset + 4, if default { 0 } else { i32::MIN }, l, c)?;
    c.extend([W::I32Const(0), W::I32GeS]);
    Ok(())
}

pub(super) fn text_value<R: Read + Seek>(
    offset: i32,
    default: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::I32Const(offset),
        W::Call(concat::word(default, l)),
        W::Call(descriptor_call("unjwXmlText", XML_TEXT, l)?),
    ]);
    Ok(())
}

pub(super) fn integer_value<R: Read + Seek>(
    offset: i32,
    default: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::I32Const(offset),
        W::I32Const(default),
        W::Call(descriptor_call("unjwXmlInteger", XML_INTEGER, l)?),
    ]);
    Ok(())
}

// A signed Java long shares the same eight bytes as a pair of int bounds.
pub(super) fn long_value<R: Read + Seek>(
    offset: i32,
    default: i64,
    l: &mut Linker<R>,
    c: &mut Code,
    context: impl Fn(&mut Linker<R>, &mut Code) -> Result<()>,
) -> Result<()> {
    context(l, c)?;
    integer_value(offset, default as i32, l, c)?;
    c.push(W::I64ExtendI32U);
    context(l, c)?;
    integer_value(offset + 4, (default >> 32) as i32, l, c)?;
    c.extend([W::I64ExtendI32U, W::I64Const(32), W::I64Shl, W::I64Or]);
    Ok(())
}

fn unwrap_mask<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if uses_descriptor_context(l)? {
        let array = l.classes.load("[Ljava/lang/Object;")?;
        c.extend([cast(array), W::I32Const(0), W::ArrayGet(array)]);
    }
    Ok(())
}

fn class_flag<R: Read + Seek>(position: i32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let default = !mappings::catalog(l)?
        .additional_class_flags
        .contains(&position);
    factory_flag(Some((position, default)), B(Engine), l, c)
}

pub(super) fn factory_flag<R: Read + Seek>(
    slot: Option<(i32, bool)>,
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let factory = l.builtin_instance(B(BuiltinFactory));
    let source = l.builtin_instance(source);
    let load = |index, c: &mut Code| {
        field(source, 6, 0, c);
        c.extend([
            cast(factory),
            W::StructGet {
                struct_type_index: factory,
                field_index: index,
            },
        ]);
    };
    if let Some((position, default)) = slot {
        let bytes = l.classes.load("[B")?;
        load(11, c);
        c.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
        if default {
            load(9, c);
        } else {
            c.push(W::I32Const(0));
        }
        c.push(W::Else);
        load(11, c);
        unwrap_mask(l, c)?;
        c.extend([
            cast(bytes),
            W::I32Const(position),
            W::ArrayGetU(bytes),
            W::End,
        ]);
    } else {
        load(9, c);
    }
    Ok(())
}

// A null mask selects the deployment defaults. A property can have both a
// field and a getter declaration, so use the source when resolving the slot.
fn guard_member<R: Read + Seek>(
    mapped: Option<bool>,
    name: &str,
    member: &Member,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<bool> {
    if mapped != Some(true) {
        return Ok(false);
    }
    let catalog = mappings::catalog(l)?;
    let entries = match member.source {
        Source::Field(_) => &catalog.fields,
        Source::Getter(..) => &catalog.getters,
        Source::Supplied => return Ok(false),
    };
    let Some(&slot) = entries.get(name).and_then(|f| f.get(&member.name)) else {
        return Ok(false);
    };
    member_choice(slot, B(Engine), l, c)?;
    c.extend([W::I32Const(member.selection), W::I32Eq, W::If(EMPTY)]);
    Ok(true)
}

// For annotation fallback, any nonzero XML choice suppresses the
// original declaration. For XML, only the exact declaration is active.
pub(super) fn executable_active<R: Read + Seek>(
    owner: &str,
    slot: Option<(i32, bool)>,
    choice: i32,
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    mapping_flag(owner, source, l, c)?;
    if let Some(slot) = slot
        && (choice != 0 || !mappings::catalog(l)?.annotation_suppressed.contains(owner))
    {
        member_choice(slot, source, l, c)?;
        c.push(W::I32Const(choice));
        c.push(if choice == 0 { W::I32Ne } else { W::I32Eq });
        c.push(W::I32And);
    }
    if choice == 0 {
        c.push(W::I32Eqz);
    }
    Ok(())
}

pub(super) fn member_choice<R: Read + Seek>(
    (position, default): (i32, bool),
    source: Builtin,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    let engine = l.builtin_instance(source);
    let factory = l.builtin_instance(B(BuiltinFactory));
    let mask = |c: &mut Code| {
        field(engine, 6, 0, c);
        c.extend([
            cast(factory),
            W::StructGet {
                struct_type_index: factory,
                field_index: 11,
            },
        ]);
    };
    mask(c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(i32::from(default)),
        W::Else,
    ]);
    mask(c);
    unwrap_mask(l, c)?;
    c.extend([
        cast(bytes),
        W::I32Const(position),
        W::ArrayGetU(bytes),
        W::End,
    ]);
    Ok(())
}

// Capture explicit attributes before Java defaults are filled in. The
// factory never supplies omitted fields, even if another mapping does.
type ArrayType = Option<std::rc::Rc<str>>;
pub(super) type XmlFields = std::collections::BTreeMap<
    String,
    (
        crate::wasm::validation_xml::mappings::scalars::Kind,
        ArrayType,
    ),
>;
#[derive(Clone, PartialEq, Eq)]
pub(super) struct XmlSlot {
    pub offset: i32,
    pub array: ArrayType,
}
type Offsets = std::rc::Rc<std::collections::BTreeMap<String, XmlSlot>>;

fn custom_offsets(custom: &custom::Registry, a: &RuntimeAnnotation, base: i32) -> Option<Offsets> {
    use crate::wasm::validation_xml::mappings::scalars::layout;
    let schema = custom.xml_fields.get(&a.descriptor)?;
    let fields = a
        .elements
        .keys()
        .filter_map(|key| Some((key.as_str(), schema.get(key)?.0)));
    Some(std::rc::Rc::new(
        layout(fields)
            .into_iter()
            .map(|(key, _, offset)| {
                (
                    key.to_owned(),
                    XmlSlot {
                        offset: base + offset as i32,
                        array: schema[key].1.clone(),
                    },
                )
            })
            .collect(),
    ))
}

// Group membership is contextual. Keep the original annotation intact for
// getAnnotation(), getAttributes() and ConstraintValidator.initialize().
#[derive(Clone, Eq, PartialEq)]
pub(super) struct Rule {
    pub(super) annotation: RuntimeAnnotation,
    pub(super) bound_offset: Option<i32>,
    pub(super) custom_offsets: Option<Offsets>,
    pub(super) flag_offset: Option<i32>,
    pub(super) implicit: Option<std::rc::Rc<str>>,
    // Only inherited constraints whose declaration differs from
    // the receiving method need a separate validator selection type.
    pub(super) declared_type: Option<std::rc::Rc<(String, Vec<String>)>>,
}

impl std::ops::Deref for Rule {
    type Target = RuntimeAnnotation;
    fn deref(&self) -> &Self::Target {
        &self.annotation
    }
}

pub(super) enum MessageSource {
    Literal(u32),
    Forwarded,
}
impl MessageSource {
    pub(super) fn operand(&self) -> W<'static> {
        match self {
            Self::Literal(id) => W::Call(*id),
            Self::Forwarded => W::LocalGet(custom::TEMPLATE),
        }
    }
}
impl Rule {
    pub(super) fn template_operand<R: Read + Seek>(
        &self,
        fallback: &str,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<MessageSource> {
        let Some(slot) = self
            .custom_offsets
            .as_ref()
            .and_then(|fields| fields.get("message"))
        else {
            return Ok(MessageSource::Literal(concat::word(fallback, l)));
        };
        descriptor_context(B(Engine), l, c)?;
        text_value(slot.offset, fallback, l, c)?;
        c.push(W::LocalSet(custom::TEMPLATE));
        Ok(MessageSource::Forwarded)
    }

    // Direct XML bounds pack two integers or a string with its inclusive
    // bit. Composed constraints may forward either member independently.
    // An absent forwarded member keeps the child's declaration.
    pub(super) fn limit_offset(&self, key: &str) -> Option<i32> {
        if let Some(fields) = &self.custom_offsets {
            return Some(fields.get(key)?.offset);
        }
        Some(
            self.bound_offset?
                + if matches!(key, "max" | "fraction") {
                    4
                } else {
                    0
                },
        )
    }

    // Identical annotations can have different validators and implicit groups.
    // Check applicability and pick the validator per declaration, but expose
    // one descriptor to the result set. Prefer the interface descriptor so
    // its implicit group is still available when explicitly requested.
    fn executable_descriptor<'a>(&'a self, rules: &'a [Rule], executable: bool) -> &'a Rule {
        if !executable || rules.len() < 2 {
            return self;
        }
        rules
            .iter()
            .find(|other| {
                other.implicit.is_some()
                    && other.flag_offset == self.flag_offset
                    && other.bound_offset == self.bound_offset
                    && other.custom_offsets == self.custom_offsets
                    && other.annotation == self.annotation
            })
            .unwrap_or(self)
    }

    pub(super) fn declared(&self) -> Self {
        Self {
            annotation: self.annotation.clone(),
            bound_offset: self.bound_offset,
            custom_offsets: self.custom_offsets.clone(),
            flag_offset: self.flag_offset,
            implicit: None,
            declared_type: None,
        }
    }
}

fn bind_interface(
    owner: &std::rc::Rc<str>,
    rules: &mut [Rule],
    targets: &mut [container::TargetRules],
) {
    for rule in rules
        .iter_mut()
        .chain(targets.iter_mut().flat_map(|t| &mut t.constraints))
    {
        if matches!(rule.descriptor.as_str(), VALID | CONVERT) {
            continue;
        }
        let groups = group_names(rule);
        if groups.contains(&DEFAULT_GROUP) && !groups.contains(&owner.as_ref()) {
            rule.implicit = Some(owner.clone());
        }
    }
}

#[derive(Clone)]
enum Source {
    Field(usize),
    Getter(MethodRef, bool),
    Supplied,
}
#[derive(Clone)]
struct Member {
    // 0 inherits annotations, 1 selects the primary XML declaration, 2+ its alternatives.
    selection: i32,
    name: String,
    ty: String,
    arguments: Vec<String>,
    source: Source,
    constraints: Vec<Rule>,
    targets: Vec<container::TargetRules>,
}

pub(super) fn property(name: &str, descriptor: &str) -> Option<String> {
    let stem = crate::wasm::validation_xml::execution::getter_stem(name, descriptor)?;
    let mut chars = stem.chars();
    let first = chars.next()?;
    if chars.clone().next().is_some_and(char::is_uppercase) {
        return Some(stem.into());
    }
    Some(format!("{}{}", first.to_lowercase(), chars.as_str()))
}

pub(super) fn flatten(custom: &custom::Registry, items: Vec<RuntimeAnnotation>) -> Vec<Rule> {
    flatten_with_offsets(custom, items, |_| (None, None))
}

// Assign factory slots by XML declaration index before expanding annotation lists.
fn flatten_with_offsets(
    custom: &custom::Registry,
    items: impl IntoIterator<Item = RuntimeAnnotation>,
    mut offset: impl FnMut(usize) -> (Option<i32>, Option<i32>),
) -> Vec<Rule> {
    let mut result = Vec::new();
    let mut push = |mut annotation: RuntimeAnnotation,
                    (bound_offset, flag_offset): (Option<i32>, Option<i32>),
                    complete: bool| {
        let custom_offsets = if complete {
            let positions = bound_offset.and_then(|base| custom_offsets(custom, &annotation, base));
            custom.complete(&mut annotation);
            positions
        } else {
            None
        };
        result.push(Rule {
            custom_offsets,
            annotation,
            bound_offset,
            flag_offset,
            implicit: None,
            declared_type: None,
        })
    };
    for (i, mut a) in items.into_iter().enumerate() {
        let slots = offset(i);
        if custom.contains(&a.descriptor) {
            push(a, slots, true);
            continue;
        }
        if !matches!(a.descriptor.as_str(), VALID | CONVERT | CONVERT_LIST)
            && !a.descriptor.starts_with(PREFIX)
        {
            if let Some(A::Array(values)) = a.elements.shift_remove("value") {
                for value in values {
                    if let A::Annotation(inner) = value
                        && custom.contains(&inner.descriptor)
                    {
                        push(inner, (None, slots.1), true);
                    }
                }
            }
            continue;
        }
        if a.descriptor.ends_with("$List;") {
            if let Some(A::Array(values)) = a.elements.shift_remove("value") {
                for value in values {
                    if let A::Annotation(inner) = value {
                        push(inner, (None, slots.1), false);
                    }
                }
            }
        } else {
            push(a, slots, false);
        }
    }
    result
}

fn members(
    custom: &custom::Registry,
    scope: &container::Scope<'_>,
    mapping: Option<&mappings::Bound>,
) -> Result<Vec<Member>> {
    use crate::java::classfile::signatures;
    let file = scope.file;
    let mut result = Vec::new();
    for (pos, f) in file
        .fields
        .iter()
        .filter(|f| f.access & STATIC == 0)
        .enumerate()
    {
        if f.access & SYNTHETIC != 0 {
            continue;
        }
        let constraints = flatten(
            custom,
            file.runtime_member_annotations(&f.name, &f.descriptor, true)?,
        );
        result.push(Member {
            targets: container::extract(
                custom,
                scope,
                f.visible_type_annotations.as_deref(),
                f.signature.as_deref(),
                false,
            )?,
            name: f.name.clone(),
            ty: f.descriptor.clone(),
            arguments: f
                .signature
                .as_deref()
                .filter(|_| {
                    !constraints.is_empty()
                        || mapping.is_some_and(|m| m.fields.contains_key(&f.name))
                })
                .and_then(signatures::field)
                .map(|ty| container::arguments(&ty, scope, &[]))
                .unwrap_or_default(),
            selection: 1,
            source: Source::Field(pos),
            constraints,
        });
    }
    for m in &file.methods {
        if m.access & (STATIC | SYNTHETIC) != 0 {
            continue;
        }
        let Some(name) = property(&m.name, &m.descriptor) else {
            continue;
        };
        let constraints = flatten(
            custom,
            file.runtime_member_annotations(&m.name, &m.descriptor, false)?,
        );
        result.push(Member {
            targets: container::extract(
                custom,
                scope,
                m.visible_type_annotations.as_deref(),
                m.signature.as_deref(),
                true,
            )?,
            ty: m.descriptor[2..].into(),
            arguments: m
                .signature
                .as_deref()
                .filter(|_| {
                    !constraints.is_empty()
                        || mapping.is_some_and(|m| m.getters.contains_key(&name))
                })
                .and_then(signatures::method)
                .map(|sig| container::arguments(&sig.result, scope, &sig.parameters))
                .unwrap_or_default(),
            name,
            selection: 1,
            source: Source::Getter(
                MethodRef {
                    class: file.name.clone(),
                    name: m.name.clone(),
                    descriptor: m.descriptor.clone(),
                },
                m.access & PRIVATE != 0,
            ),
            constraints,
        });
    }
    Ok(result)
}

pub(super) fn group_names(a: &Rule) -> Vec<&str> {
    let mut names = Vec::new();
    if let Some(A::Array(groups)) = a.elements.get("groups") {
        for group in groups {
            if let A::Class(name) = group
                && let Some(name) = name.strip_prefix('L').and_then(|n| n.strip_suffix(';'))
            {
                names.push(name);
            }
        }
    }
    if names.is_empty() {
        names.push(DEFAULT_GROUP);
    }
    if let Some(group) = a.implicit.as_deref() {
        names.push(group);
    }
    names
}

fn active<R: Read + Seek>(a: &Rule, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let names = group_names(a);
    let array = l.classes.load("[Ljava/lang/Class;")?;
    let assigned = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        l,
    )?;
    c.extend([
        W::LocalGet(5),
        cast(array),
        W::ArrayLen,
        W::I32Eqz,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(i32::from(names.contains(&DEFAULT_GROUP))),
        W::Else,
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(BlockType::Result(ValType::I32)),
        W::Loop(EMPTY),
        W::LocalGet(5),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
        W::LocalSet(TEMP),
    ]);
    for group in names {
        let ty = l.classes.load(group)?;
        c.extend([
            W::I32Const(1),
            W::Call(l.class_mirror(ty).1),
            W::LocalGet(TEMP),
            W::Call(assigned),
        ]);
        if a.implicit.as_deref() == Some(group) {
            c.extend([
                W::LocalGet(2),
                W::Call(l.class_mirror(ty).1),
                W::RefEq,
                W::I32Eqz,
                W::I32And,
            ]);
        }
        c.extend([W::BrIf(1), W::Drop]);
    }
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(INDEX),
        W::LocalGet(5),
        cast(array),
        W::ArrayLen,
        W::I32LtU,
        W::BrIf(0),
        W::End,
        W::I32Const(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

fn read<R: Read + Seek>(owner: u32, m: &Member, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    if matches!(m.source, Source::Supplied) {
        c.extend([W::LocalGet(4), W::LocalSet(CURRENT)]);
        return Ok(());
    }
    // validateValue never reads a bean. A getter is read only after group selection.
    c.extend([
        W::LocalGet(READ),
        W::I32Eqz,
        W::If(EMPTY),
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(4),
        W::Else,
    ]);
    match &m.source {
        Source::Supplied => unreachable!(),
        Source::Field(index) => field(owner, l.classes.field_index(owner, *index), 1, c),
        Source::Getter(method, private) => {
            let interface = l.classes.is_interface(owner);
            let call = if *private {
                l.special_call(owner, method, interface)?.0
            } else {
                l.virtual_call(owner, method, interface)?.0
            };
            c.extend([W::LocalGet(1), W::Call(call)]);
        }
    }
    if let Some(primitive) = Primitive::of(m.ty.as_bytes()[0]) {
        c.push(W::Call(static_call(
            owner,
            Builtin::Wrapper(primitive),
            "valueOf",
            &primitive.factory_descriptor(),
            l,
        )?));
    }
    c.extend([
        W::End,
        W::LocalSet(CURRENT),
        W::I32Const(1),
        W::LocalSet(READ),
        W::End,
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let assigned = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        l,
    )?;
    start(l, c)?;
    let (mut custom, sequences, beans) = plan(l)?;
    custom.check_declarations(2, l, c)?;
    custom.messages = messages::Messages::read(l)?;
    custom.track_visits = sequences.has_sequences() || beans.iter().any(|b| b.defaults.is_some());
    sequences.emit(false, l, c)?;
    c.extend([W::LocalGet(5), W::LocalSet(sequence_default::REQUESTED)]);
    let mut depth = 0;
    for Bean {
        mapped,
        name,
        properties,
        class_rules,
        defaults,
        invalid_conversions,
    } in beans
    {
        let owner = l.classes.load(&name)?;
        c.extend([
            W::Call(l.class_mirror(owner).1),
            W::LocalGet(2),
            W::Call(assigned),
        ]);
        select_mapping(mapped, &name, l, c)?;
        c.push(W::If(EMPTY));
        check_conversions(&invalid_conversions, mapped, &name, &properties, l, c)?;
        if let Some(steps) = &defaults {
            if steps.is_empty() {
                throw(B(GroupException), l, c);
                c.push(W::End);
                continue;
            }
            sequence_default::begin(steps, l, c)?;
        }
        if !class_rules.is_empty() {
            c.extend([
                W::LocalGet(3),
                W::RefIsNull,
                W::If(EMPTY),
                W::LocalGet(1),
                W::LocalSet(CURRENT),
            ]);
            for a in &class_rules {
                active(a, l, c)?;
                if let Some(position) = a.flag_offset {
                    class_flag(position, l, c)?;
                    c.push(W::I32And);
                }
                c.push(W::If(EMPTY));
                let visit = visits::begin(&custom, l, c)?;
                custom.emit(a, &format!("L{name};"), &[], None, &[], l, c)?;
                visits::end(visit, l, c)?;
                c.push(W::End);
            }
            c.push(W::End);
        }
        for member in properties {
            let key = concat::word(&member.name, l);
            c.extend([
                W::LocalGet(3),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
                W::I32Const(1),
                W::Else,
                W::Call(key),
                W::LocalGet(3),
                W::Call(l.string_equals()),
                W::End,
                W::If(EMPTY),
                W::I32Const(1),
                W::LocalSet(MATCHED),
                W::I32Const(0),
                W::LocalSet(READ),
            ]);
            let guarded = guard_member(mapped, &name, &member, l, c)?;
            validate_member(
                owner,
                &member,
                PathName::Literal(key),
                defaults.is_some(),
                &custom,
                &mut depth,
                l,
                c,
            )?;
            if guarded {
                c.push(W::End);
            }
            c.push(W::End);
        }
        if let Some(steps) = defaults {
            sequence_default::end(steps.len(), c);
        }
        c.push(W::End);
    }
    c.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::LocalGet(MATCHED),
        W::I32Or,
        W::I32Eqz,
        W::If(EMPTY),
    ]);
    throw(ILLEGAL, l, c);
    c.extend([W::End, W::LocalGet(RESULT)]);
    custom.extractors.dispatch(false, l, c);
    Ok(locals(depth))
}

// Comparisons must evaluate both getters once, before null handling.
pub(super) const EL_LEFT: u32 = 22;
pub(super) const EL_RIGHT: u32 = 23;

fn locals(depth: usize) -> Vec<ValType> {
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ];
    locals.extend([PAYLOAD; 3]);
    locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]);
    locals.extend([PAYLOAD; 5]);
    locals.extend(container::locals(depth));
    locals
}

pub(super) fn failure<R: Read + Seek>(
    id: custom::RuleId<'_>,
    key: Option<PathName>,
    layers: &[container::Layer],
    source: MessageSource,
    message: &messages::Text,
    custom: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    owners(c);
    cascade::path(key, layers, false, l, c)?;
    let template = source.operand();
    messages::callback::choose(custom, id, template.clone(), l, c, |l, c| {
        if matches!(source, MessageSource::Forwarded) {
            messages::callback::forwarded(id, l, c)
        } else {
            message.emit(l, c)
        }
    })?;
    c.push(W::LocalSet(TEMP));
    record(id, template, W::LocalGet(TEMP), l, c)
}
pub(super) fn owners(c: &mut Code) {
    c.extend([
        W::LocalGet(RESULT),
        W::LocalGet(ROOT),
        W::LocalGet(ROOT_TYPE),
        W::LocalGet(CURRENT),
    ]);
}
pub(super) fn record<R: Read + Seek>(
    id: custom::RuleId<'_>,
    template: W<'static>,
    message: W<'static>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([template, message, W::LocalGet(1)]);
    id.emit(l, c, |_, c| c.push(W::LocalGet(2)))?;
    cascade::invocation(l, c);
    descriptor_context(B(Engine), l, c)?;
    c.extend([
        W::StructNew(l.builtin_instance(B(Failure))),
        W::Call(virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?),
        W::Drop,
        W::I32Const(1),
        W::LocalSet(sequence_default::FAILED),
    ]);
    Ok(())
}

pub(super) struct Bean {
    mapped: Option<bool>,
    name: String,
    properties: Vec<Member>,
    invalid_conversions: Vec<usize>,
    class_rules: Vec<Rule>,
    defaults: Option<Vec<String>>,
}
// Only active field declarations participate in group conversion errors.
fn check_conversions<R: Read + Seek>(
    invalid: &[usize],
    mapped: Option<bool>,
    name: &str,
    properties: &[Member],
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    for &i in invalid {
        let guarded = guard_member(mapped, name, &properties[i], l, c)?;
        throw(B(DeclarationException), l, c);
        if !guarded {
            break;
        }
        c.push(W::End);
    }
    Ok(())
}

// The check and descriptor entry points may be linked in either order.
// Assign stable indices independently of class loading and hash iteration.
fn scan_classes<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<(
    custom::Registry,
    sequence::Sequences,
    Vec<String>,
    info::executable::Hierarchy,
)> {
    let mut hierarchy = info::executable::Hierarchy::default();
    let mut sequences = sequence::Sequences::default();
    let mut candidates = Vec::new();
    let mut custom = custom::Registry::default();
    custom.extractors.services(l)?;
    for name in l.classes.classpath_class_names() {
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        // A custom provider can also arrive through a proxy or a dynamically
        // defined class. Keep ordinary metadata queries free of member lookup.
        custom.custom_interpolator |= file.may_instantiate_any(&[Interpolator.name()]);
        custom.custom_names |= file.may_instantiate_any(&[NameProvider.name()]);
        custom.custom_factory |= file.may_instantiate_any(&[instances::provider().name()]);
        hierarchy.record(&file, l);
        extractor::context::collect(&mut custom.extractors, &file)?;
        sequences.collect(&file)?;
        custom.collect(&file)?;
        let mut annotated = file.access & crate::java::classfile::ANNOTATION == 0
            && !file
                .runtime_annotations(|d| !d.starts_with("Ljava/"))?
                .is_empty();
        file.visit_member_annotations(|_, desc| annotated |= !desc.starts_with("Ljava/"))?;
        if !annotated
            && !file
                .fields
                .iter()
                .any(|f| f.visible_type_annotations.is_some())
            && !file
                .methods
                .iter()
                .any(|m| m.visible_type_annotations.is_some())
        {
            continue;
        }
        candidates.push(name);
    }
    custom.extractors.bind_subtypes(&hierarchy.children, l);
    custom.extractors.index_defaults(&hierarchy.children, l)?;
    candidates.sort_unstable();
    Ok((custom, sequences, candidates, hierarchy))
}

pub(super) fn plan<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<(custom::Registry, sequence::Sequences, Vec<Bean>)> {
    let (custom, sequences, beans, _) = plan_with_hierarchy(l)?;
    Ok((custom, sequences, beans))
}

fn plan_with_hierarchy<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<(
    custom::Registry,
    sequence::Sequences,
    Vec<Bean>,
    info::executable::Hierarchy,
)> {
    let (mut custom, sequences, mut candidates, hierarchy) = scan_classes(l)?;
    let mappings = mappings::configured(&mut custom, l)?;
    info::executable::collect(
        l,
        &mut custom,
        &sequences,
        &candidates,
        &hierarchy,
        false,
        &mappings,
    )?;
    if !mappings.is_empty() {
        candidates.extend(mappings.keys().cloned());
        candidates.sort_unstable();
        candidates.dedup();
    }
    let mut beans = Vec::new();
    for name in candidates {
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        let scope = container::Scope::new(&file, l);
        let mapping = mappings.get(&name);
        let split = mapping.is_some();
        for mapped in [false, true] {
            if mapped && !split {
                break;
            }
            let variant = if mapped { mapping } else { None };
            let mut properties = members(&custom, &scope, variant)?;
            let mut class_rules = if file.access & crate::java::classfile::ANNOTATION == 0 {
                flatten(&custom, file.runtime_annotations(|_| true)?)
            } else {
                Vec::new()
            };
            let defaults = sequences.mapped_defaults(&name, variant);
            if let Some(spec) = variant {
                if spec.ignore_class {
                    class_rules.clear();
                }
                if let Some(site) = &spec.class_rules {
                    class_rules.extend(site.constraints(&custom));
                }
                // An omitted XML field inherits the bean's annotation policy,
                // even if its own XML entry had suppressed annotations.
                let mut variants = Vec::with_capacity(properties.len());
                for mut member in properties {
                    let count = spec.choices(&member).len();
                    let original = (!spec.ignore
                        && count > 0
                        && (!member.constraints.is_empty() || !member.targets.is_empty()))
                    .then(|| member.clone());
                    for choice in 2..=count {
                        let mut alternative = member.clone();
                        alternative.selection = choice as i32;
                        spec.merge(&custom, &mut alternative);
                        variants.push(alternative);
                    }
                    spec.merge(&custom, &mut member);
                    variants.push(member);
                    if let Some(mut original) = original {
                        original.selection = 0;
                        variants.push(original);
                    }
                }
                properties = variants;
            }
            if defaults.is_none()
                && class_rules.is_empty()
                && properties
                    .iter()
                    .all(|m| m.constraints.is_empty() && m.targets.is_empty())
            {
                continue;
            }
            if file.access & INTERFACE != 0 {
                let owner = std::rc::Rc::from(name.as_str());
                bind_interface(&owner, &mut class_rules, &mut []);
                for member in &mut properties {
                    bind_interface(&owner, &mut member.constraints, &mut member.targets);
                }
            }
            for rule in &class_rules {
                custom.register(rule, &format!("L{name};"));
            }
            for m in &properties {
                custom.register_member(&m.ty, &m.constraints, &m.targets);
            }
            beans.push(Bean {
                mapped: split.then_some(mapped),
                name: name.clone(),
                invalid_conversions: properties
                    .iter()
                    .enumerate()
                    .filter_map(|(i, m)| {
                        sequences
                            .invalid_conversions(&m.constraints, &m.targets)
                            .then_some(i)
                    })
                    .collect(),
                properties,
                class_rules,
                defaults,
            });
        }
    }
    custom.finish_catalog();
    Ok((custom, sequences, beans, hierarchy))
}

#[allow(clippy::too_many_arguments)]
fn validate_member<R: Read + Seek>(
    owner: u32,
    member: &Member,
    key: PathName,
    default_sequence: bool,
    custom: &custom::Registry,
    depth: &mut usize,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    // For application wrappers @Valid cascades to the wrapper itself as
    // well as its extracted content. Keep built-in container semantics.
    let mut wrappers = Vec::new();
    let rule = |step| container::TargetRules {
        steps: vec![step],
        additional_bounds: Box::default(),
        arguments: Vec::new(),
        ty: "Ljava/lang/Object;".into(),
        constraints: Vec::new(),
    };
    let legacy = if member.constraints.iter().any(|a| a.descriptor == VALID) {
        let builtin = container::legacy(&member.ty, &custom.extractors, l)?;
        if builtin.is_none() {
            wrappers = custom.extractors.cascade(&member.ty, l, c)?;
        }
        builtin.map(rule)
    } else {
        None
    };
    let explicit = |target: &container::TargetRules, argument| matches!(target.steps.as_slice(), [(_, index)] if Some(*index) == argument);
    for target in std::iter::once(None).chain(member.targets.iter().map(Some)) {
        let (ty, annotations) = target.map_or((&member.ty, &member.constraints), |t| {
            (&t.ty, &t.constraints)
        });
        for a in annotations {
            if a.descriptor == CONVERT {
                if !annotations.iter().any(|a| a.descriptor == VALID) {
                    throw(B(DeclarationException), l, c);
                }
                continue;
            }
            let cascading = a.descriptor == VALID;
            let mut extractor = target;
            if cascading {
                if !ty.starts_with('L') && !ty.starts_with("[L") {
                    continue;
                }
                if target.is_none() {
                    if let Some(legacy) = &legacy
                        && member.targets.iter().any(|t| {
                            t.steps == legacy.steps
                                && t.constraints.iter().any(|a| a.descriptor == VALID)
                        })
                    {
                        continue;
                    }
                    extractor = legacy.as_ref();
                }
                c.extend([W::LocalGet(3), W::RefIsNull]);
                if default_sequence {
                    sequence_default::cascade_stage(c);
                    c.push(W::I32And);
                }
            } else {
                active(a, l, c)?;
                if let Some(position) = a.flag_offset {
                    factory_flag(Some((position, true)), B(Engine), l, c)?;
                    c.push(W::I32And);
                }
            }
            c.push(W::If(EMPTY));
            let visit = if cascading {
                None
            } else {
                visits::begin(custom, l, c)?
            };
            c.push(W::Block(EMPTY));
            if !matches!(member.source, Source::Supplied) {
                traversal::guard(member, cascading, l, c)?;
            }
            read(owner, member, l, c)?;
            let (mut layers, resumes) = if let Some(target) = extractor {
                let optional = cascading && wrappers.iter().any(|&slot| explicit(target, slot));
                container::enter(target, cascading, optional, custom, depth, l, c)?
            } else {
                Default::default()
            };
            if cascading {
                cascade::descend(custom, key, annotations, &layers, l, c)?;
                if target.is_none() {
                    for &argument in &wrappers {
                        // Explicit @Valid on the same argument handles this edge.
                        if member.targets.iter().any(|t| {
                            explicit(t, argument)
                                && t.constraints.iter().any(|a| a.descriptor == VALID)
                        }) {
                            continue;
                        }
                        let name = &member.ty[1..member.ty.len() - 1];
                        let Some(choice) = custom.extractors.choices(name, argument, true) else {
                            continue;
                        };
                        let (layer, resume) = container::enter_custom(
                            choice,
                            name,
                            Some(Vec::new()),
                            &[],
                            custom,
                            l,
                            c,
                        )?;
                        *depth = (*depth).max(1);
                        cascade::descend(custom, key, annotations, &[layer], l, c)?;
                        custom.extractors.finish(resume, c);
                    }
                }
            } else {
                let (ty, arguments) = match a.declared_type.as_deref() {
                    Some((declared, args)) => (declared, args),
                    None => (ty, target.map_or(&member.arguments, |t| &t.arguments)),
                };
                container::emit_constraint(
                    ty,
                    target.map_or(&[], |t| t.additional_bounds.as_ref()),
                    arguments,
                    a.executable_descriptor(annotations, custom.executable),
                    &mut layers,
                    key,
                    custom,
                    depth,
                    l,
                    c,
                )?;
            }
            container::leave(layers, resumes, custom, c);
            c.push(W::End);
            visits::end(visit, l, c)?;
            c.push(W::End);
        }
    }

    Ok(())
}

fn start<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let groups = l.classes.load("[Ljava/lang/Class;")?;
    c.extend([
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(INDEX),
        W::LocalGet(5),
        cast(groups),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(5),
        cast(groups),
        W::LocalGet(INDEX),
        W::ArrayGet(groups),
        W::LocalSet(TEMP),
    ]);
    nonnull_with(TEMP, ILLEGAL, l, c);
    c.extend([
        W::LocalGet(TEMP),
        W::Call(virtual_call(Builtin::Class, "isInterface", "()Z", l)?),
        W::I32Eqz,
        W::If(EMPTY),
    ]);
    throw(ERROR, l, c);
    c.push(W::End);
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    cascade::begin(l, c)?;
    Ok(())
}
