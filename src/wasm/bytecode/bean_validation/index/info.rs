//! Build only the metadata requested by Validator.getConstraintsForClass.
//! Reuse the constraint catalog without invoking application getters.
use super::*;
pub(in crate::wasm::bytecode::bean_validation) mod executable;
use custom::metadata::{LOOKUP, collection};

#[derive(Clone, Copy)]
pub enum Query {
    Describe,
    Type,
    Has,
    Constrained,
    Lookup,
    Set(u32),
}

const RULES: u32 = 2;
const BY_NAME: u32 = 3;
const PROPERTIES: u32 = 4;
const ITEM: u32 = 5;
const DIRECT: u32 = 6;
const CONVERSIONS: u32 = 7;
const CHILDREN: u32 = 8;
const ARGS: u32 = 9;
const PARENT: u32 = 10;
const NODE: u32 = 11;
const KEY: u32 = 12;
const BEAN_HEAD: u32 = 13;
const RULE: u32 = 14;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";

pub(in crate::wasm::bytecode::bean_validation) fn emit<R: Read + Seek>(
    query: Query,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match query {
        Query::Describe => {
            return describe(class, l, c);
        }
        Query::Type => field(class, 0, 0, c),
        Query::Set(slot) => {
            field(class, slot, 0, c);
            c.push(W::Call(static_call(
                class,
                J(C::Collections),
                "unmodifiableSet",
                "(Ljava/util/Set;)Ljava/util/Set;",
                l,
            )?));
        }
        Query::Has | Query::Constrained => {
            let empty = virtual_call(J(C::Set), "isEmpty", "()Z", l)?;
            field(class, 1, 0, c);
            c.push(W::Call(empty));
            if matches!(query, Query::Constrained) {
                field(class, 3, 0, c);
                c.extend([W::Call(empty), W::I32And]);
            }
            c.push(W::I32Eqz);
        }
        Query::Lookup => {
            nonnull_with(1, ILLEGAL, l, c);
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
                W::If(EMPTY),
            ]);
            throw(ILLEGAL, l, c);
            c.push(W::End);
            field(class, 2, 0, c);
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(J(C::Map), "get", GET, l)?),
            ]);
        }
    }
    Ok(Vec::new())
}

fn describe<R: Read + Seek>(caller: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull_with(1, ILLEGAL, l, c);
    let (registry, _, beans, hierarchy) = plan_with_hierarchy(l)?;
    let getters = hierarchy.getter_types(&beans);
    registry.check_declarations(1, l, c)?;
    let assigned = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        l,
    )?;
    let lookup = static_call(caller, B(DescriptorImpl), "unjwDescriptor", LOOKUP, l)?;
    let add = virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?;
    let get = virtual_call(J(C::Map), "get", GET, l)?;
    let put = virtual_call(
        J(C::Map),
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    let property = l.builtin_instance(B(PropertyInfoImpl));
    collection(J(C::LinkedHashSet), RULES, l, c)?;
    collection(J(C::LinkedHashMap), BY_NAME, l, c)?;
    collection(J(C::LinkedHashSet), PROPERTIES, l, c)?;
    for bean in beans {
        let owner = l.classes.load(&bean.name)?;
        c.extend([
            W::Call(l.class_mirror(owner).1),
            W::LocalGet(1),
            W::Call(assigned),
        ]);
        select_mapping(bean.mapped, &bean.name, l, c)?;
        c.push(W::If(EMPTY));
        check_conversions(
            &bean.invalid_conversions,
            bean.mapped,
            &bean.name,
            &bean.properties,
            l,
            c,
        )?;
        if bean.defaults.as_ref().is_some_and(|steps| steps.is_empty()) {
            throw(B(GroupException), l, c);
            c.push(W::End);
            continue;
        }
        for a in bean.class_rules {
            if matches!(a.descriptor.as_str(), VALID | CONVERT) {
                continue;
            }
            if let Some(position) = a.flag_offset {
                class_flag(position, l, c)?;
                c.push(W::If(EMPTY));
            }
            c.push(W::LocalGet(RULES));
            descriptor_id(&registry, &a, l, c)?;
            c.extend([
                W::Call(lookup),
                W::LocalTee(RULE),
                W::Call(add),
                W::Drop,
                W::LocalGet(BEAN_HEAD),
            ]);
            site(&a, owner, "TYPE", bean.defaults.as_deref(), l, c)?;
            c.push(W::LocalSet(BEAN_HEAD));
            if a.flag_offset.is_some() {
                c.push(W::End);
            }
        }
        for m in bean.properties {
            if m.constraints.is_empty() && m.targets.is_empty() {
                continue;
            }
            let guarded = guard_member(bean.mapped, &bean.name, &m, l, c)?;
            let name = concat::word(&m.name, l);
            c.extend([
                W::LocalGet(BY_NAME),
                W::Call(name),
                W::Call(get),
                W::LocalTee(ITEM),
                W::RefIsNull,
                W::If(EMPTY),
            ]);
            collection(J(C::LinkedHashSet), DIRECT, l, c)?;
            collection(J(C::LinkedHashSet), CONVERSIONS, l, c)?;
            collection(J(C::LinkedHashSet), CHILDREN, l, c)?;
            collection(J(C::LinkedHashMap), ARGS, l, c)?;
            let overrides = match &m.source {
                Source::Getter(method, false) => getters.get(method),
                _ => None,
            };
            if let Some(types) = overrides {
                c.push(W::Block(BlockType::Result(PAYLOAD)));
                for &(_, child, result) in types {
                    let receiver = l.classes.load(child)?;
                    c.extend([
                        W::Call(l.class_mirror(receiver).1),
                        W::LocalGet(1),
                        W::Call(assigned),
                        W::If(EMPTY),
                        W::Call(executable::mirror(result, l)?),
                        W::Br(1),
                        W::End,
                    ]);
                }
            }
            c.push(W::Call(executable::mirror(&m.ty, l)?));
            if overrides.is_some() {
                c.push(W::End);
            }
            c.extend([
                W::LocalGet(DIRECT),
                W::Call(name),
                W::I32Const(0),
                W::LocalGet(CONVERSIONS),
                W::LocalGet(CHILDREN),
                W::LocalGet(ARGS),
                W::RefNull(NULL_REF),
                W::StructNew(property),
                W::LocalSet(ITEM),
                W::LocalGet(BY_NAME),
                W::Call(name),
                W::LocalGet(ITEM),
                W::Call(put),
                W::Drop,
                W::LocalGet(PROPERTIES),
                W::LocalGet(ITEM),
                W::Call(add),
                W::Drop,
                W::End,
            ]);
            let kind = if matches!(m.source, Source::Field(_)) {
                "FIELD"
            } else {
                "METHOD"
            };
            attach(
                &registry,
                lookup,
                owner,
                property,
                kind,
                bean.defaults.as_deref(),
                &m.constraints,
                &m.targets,
                l,
                c,
            )?;
            if guarded {
                c.push(W::End);
            }
        }
        c.push(W::End);
    }
    c.extend([
        W::LocalGet(1),
        W::LocalGet(RULES),
        W::LocalGet(BY_NAME),
        W::LocalGet(PROPERTIES),
        W::LocalGet(BEAN_HEAD),
    ]);
    field(l.builtin_instance(B(Engine)), 4, 0, c);
    field(l.builtin_instance(B(Engine)), 6, 0, c);
    c.push(W::StructNew(l.builtin_instance(B(BeanInfoImpl))));
    let mut locals = vec![PAYLOAD; 13];
    if registry.has_alternatives() {
        locals.push(ValType::I32);
    }
    Ok(locals)
}

// A shared annotation may be declared on a field and a getter, or again in
// a subclass. Filter its occurrences before deduplicating the result set.
// A direct query on the declaring interface sees only declared groups.
// An implementing class or a subinterface also sees the implicit group.
fn descriptor_id<R: Read + Seek>(
    registry: &custom::Registry,
    rule: &Rule,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let source = if registry.executable {
        B(BeanInfoImpl)
    } else {
        B(Engine)
    };
    registry.selected(
        rule,
        custom::Selection::Descriptor {
            source,
            choice_local: if registry.executable {
                executable::choice_local(registry)
            } else {
                RULE + 1
            },
        },
        l,
        c,
        |l, c| {
            registry.descriptor_id(rule).emit(l, c, |l, c| {
                if registry.executable {
                    field(l.builtin_instance(B(BeanInfoImpl)), 0, 0, c);
                } else {
                    c.push(W::LocalGet(1));
                }
            })
        },
    )?;
    descriptor_context(source, l, c)
}

fn site<R: Read + Seek>(
    rule: &Rule,
    owner: u32,
    kind: &str,
    defaults: Option<&[String]>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let constant = l.object_constant(Builtin::Annotation(annotation::Class::ElementType), kind);
    let mut expanded = false;
    if let Some(steps) = defaults {
        for name in group_names(rule) {
            let group = l.classes.load(name)?;
            for step in steps {
                let requested = l.classes.load(step)?;
                expanded |= l.classes.is_assignable(requested, group);
            }
        }
    }
    c.extend([
        W::LocalGet(RULE),
        W::Call(l.initialize(constant.owner)),
        W::GlobalGet(constant.index),
        W::LocalGet(1),
        W::Call(l.class_mirror(owner).1),
        W::RefEq,
        W::I32Const(i32::from(expanded)),
        W::StructNew(l.builtin_instance(B(RuleSite))),
    ]);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn attach<R: Read + Seek>(
    registry: &custom::Registry,
    lookup: u32,
    owner: u32,
    property: u32,
    declaration: &str,
    defaults: Option<&[String]>,
    constraints: &[Rule],
    targets: &[container::TargetRules],
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let add = virtual_call(J(C::Set), "add", "(Ljava/lang/Object;)Z", l)?;
    let get = virtual_call(J(C::Map), "get", GET, l)?;
    let put = virtual_call(
        J(C::Map),
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    // Walk each type path from the property. Shared prefixes refer
    // to the same node, including when a getter augments a field.
    for target in std::iter::once(None).chain(targets.iter().map(Some)) {
        let mut owner_type = property;
        c.extend([W::LocalGet(ITEM), W::LocalSet(NODE)]);
        let mut annotations = constraints;
        if let Some(target) = target {
            annotations = &target.constraints;
            let element = l.builtin_instance(B(TypeInfoImpl));
            // Hibernate Validator exposes a class on directly constrained
            // elements and along cascaded paths. A grouping node alone has
            // no element class, even when its generic signature is known.
            let cascaded = annotations.iter().any(|a| a.descriptor == VALID);
            for (depth, (container, arg)) in target.steps.iter().enumerate() {
                let container = l.classes.load(container)?;
                let ty = match target.steps.get(depth + 1) {
                    Some((next, _)) if cascaded => Some(l.classes.load(next)?),
                    Some(_) => None,
                    None => Some(
                        l.classes.load(
                            target
                                .ty
                                .strip_prefix('L')
                                .and_then(|s| s.strip_suffix(';'))
                                .unwrap_or(&target.ty),
                        )?,
                    ),
                };
                let boxed = l.wrapper_factory(Primitive::Int);
                c.extend([
                    W::LocalGet(NODE),
                    W::LocalSet(PARENT),
                    W::I32Const(i32::from(*arg)),
                    W::Call(boxed),
                    W::LocalSet(KEY),
                ]);
                field(owner_type, 6, PARENT, c);
                c.extend([
                    W::LocalGet(KEY),
                    W::Call(get),
                    W::LocalTee(NODE),
                    W::RefIsNull,
                    W::If(EMPTY),
                ]);
                for slot in [DIRECT, CONVERSIONS, CHILDREN] {
                    collection(J(C::LinkedHashSet), slot, l, c)?;
                }
                collection(J(C::LinkedHashMap), ARGS, l, c)?;
                c.extend([
                    W::RefNull(NULL_REF),
                    W::LocalGet(DIRECT),
                    W::Call(l.class_mirror(container).1),
                    W::I32Const(0),
                    W::LocalGet(CONVERSIONS),
                    W::LocalGet(CHILDREN),
                    W::LocalGet(ARGS),
                    W::LocalGet(KEY),
                    W::RefNull(NULL_REF),
                    W::StructNew(element),
                    W::LocalSet(NODE),
                ]);
                field(owner_type, 5, PARENT, c);
                c.extend([W::LocalGet(NODE), W::Call(add), W::Drop]);
                field(owner_type, 6, PARENT, c);
                c.extend([
                    W::LocalGet(KEY),
                    W::LocalGet(NODE),
                    W::Call(put),
                    W::Drop,
                    W::End,
                ]);
                // A later getter or field may supply a type for an
                // existing prefix. Never clear a type already supplied.
                if let Some(ty) = ty {
                    c.extend([
                        W::LocalGet(NODE),
                        cast(element),
                        W::Call(l.class_mirror(ty).1),
                        W::StructSet {
                            struct_type_index: element,
                            field_index: 0,
                        },
                    ]);
                }
                owner_type = element;
            }
        }
        for a in annotations {
            match a.descriptor.as_str() {
                VALID => c.extend([
                    W::LocalGet(NODE),
                    cast(owner_type),
                    W::I32Const(1),
                    W::StructSet {
                        struct_type_index: owner_type,
                        field_index: 3,
                    },
                ]),
                CONVERT => {
                    let class = |key: &str| match a.elements.get(key) {
                        Some(A::Class(desc)) => desc.strip_prefix('L')?.strip_suffix(';'),
                        _ => None,
                    };
                    let Some(to) = class("to") else {
                        throw(B(DeclarationException), l, c);
                        continue;
                    };
                    let from = l.classes.load(class("from").unwrap_or(DEFAULT_GROUP))?;
                    let to = l.classes.load(to)?;
                    field(owner_type, 4, NODE, c);
                    c.extend([
                        W::Call(l.class_mirror(from).1),
                        W::Call(l.class_mirror(to).1),
                        W::StructNew(l.builtin_instance(B(ConversionInfoImpl))),
                        W::Call(add),
                        W::Drop,
                    ]);
                }
                _ => {
                    if let Some(position) = a.flag_offset {
                        let source = if registry.executable {
                            B(BeanInfoImpl)
                        } else {
                            B(Engine)
                        };
                        factory_flag(Some((position, true)), source, l, c)?;
                        c.push(W::If(EMPTY));
                    }
                    field(owner_type, 1, NODE, c);
                    let descriptor = a.executable_descriptor(annotations, registry.executable);
                    descriptor_id(registry, descriptor, l, c)?;
                    c.extend([
                        W::Call(lookup),
                        W::LocalTee(RULE),
                        W::Call(add),
                        W::Drop,
                        W::LocalGet(NODE),
                        cast(owner_type),
                    ]);
                    let (kind, slot) = if target.is_some() {
                        ("TYPE_USE", finder::ELEMENT_SITES)
                    } else {
                        (declaration, finder::PROPERTY_SITES)
                    };
                    field(owner_type, slot, NODE, c);
                    site(a, owner, kind, defaults, l, c)?;
                    c.push(W::StructSet {
                        struct_type_index: owner_type,
                        field_index: slot,
                    });
                    if a.flag_offset.is_some() {
                        c.push(W::End);
                    }
                }
            }
        }
    }
    Ok(())
}
