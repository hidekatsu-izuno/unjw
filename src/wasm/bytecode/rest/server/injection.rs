//! Append injection sites to the ordinary resource parameters once, at
//! registration. The request path only sees a flat argument array and
//! prelinked constructor, setter and field adapters.
use super::*;
use crate::java::classfile::{
    ClassFile, FINAL, MethodRef, PUBLIC, RuntimeAnnotation, STATIC, SYNTHETIC,
};
use crate::wasm::{
    archive_runtime::rest::{constructor as choose, injectable},
    bytecode::reflection,
};
use anyhow::{Context, ensure};
use std::{collections::BTreeSet, rc::Rc};

pub(super) const ELEMENT: &str = "java/lang/reflect/AnnotatedElement";
const PARAM: &str = "java/lang/reflect/Parameter";
const FIELD: &str = "java/lang/reflect/Field";
const CTOR: &str = "java/lang/reflect/Constructor";
const PARAMS: &str = "()[Ljava/lang/reflect/Parameter;";

#[derive(Eq, PartialEq, Hash)]
struct Object {
    constructor: Option<u32>,
    args: Vec<Value>,
    members: Vec<(u32, bool, Value)>,
}
#[derive(Eq, PartialEq, Hash)]
enum Value {
    Slot(i32),
    Bean(Object),
}
#[derive(Default, Eq, PartialEq, Hash)]
struct Layout {
    context_mask: u8,
    count: i32,
    sites: Vec<(u32, MethodRef, Option<i32>)>,
    // Overrides for flattened sites whose scope differs from the method.
    encoded: std::collections::BTreeMap<usize, bool>,
    receiver: Option<Object>,
    beans: Vec<(i32, Object)>,
}
pub(in crate::wasm::bytecode) struct Route {
    resource: u32,
    method: u32,
    single: bool,
    layout: Option<Layout>,
}

const ENCODED: &str = "Ljakarta/ws/rs/Encoded;";
fn encoded(attrs: &[RuntimeAnnotation]) -> bool {
    attrs.iter().any(|a| a.descriptor == ENCODED)
}

fn bean(attrs: &[RuntimeAnnotation]) -> bool {
    attrs
        .iter()
        .any(|a| a.descriptor == "Ljakarta/ws/rs/BeanParam;")
}
fn owner(ty: &str) -> Result<&str> {
    ty.strip_prefix('L')
        .and_then(|s| s.strip_suffix(';'))
        .context("invalid REST bean type")
}
impl Layout {
    fn value<R: Read + Seek>(
        &mut self,
        class: u32,
        member: &MethodRef,
        index: Option<i32>,
        ty: &str,
        attrs: &[RuntimeAnnotation],
        active: &mut BTreeSet<String>,
        l: &mut Linker<R>,
    ) -> Result<Value> {
        if bean(attrs) {
            let first = self.sites.len();
            let object = self.object(owner(ty)?, active, false, l)?;
            if encoded(attrs) {
                self.mark_encoded(first);
            }
            return Ok(Value::Bean(object));
        }
        self.context_mask |= contexts::kind(ty, attrs);
        let slot = self.count + self.sites.len() as i32;
        if encoded(attrs) {
            self.encoded.insert(self.sites.len(), true);
        }
        self.sites.push((class, member.clone(), index));
        Ok(Value::Slot(slot))
    }
    fn mark_encoded(&mut self, first: usize) {
        self.encoded
            .extend((first..self.sites.len()).map(|i| (i, true)));
    }
    fn object<R: Read + Seek>(
        &mut self,
        name: &str,
        active: &mut BTreeSet<String>,
        root: bool,
        l: &mut Linker<R>,
    ) -> Result<Object> {
        ensure!(active.insert(name.to_owned()), "recursive REST bean {name}");
        let file = l.classes.bean_file(name).context("missing REST bean")?;
        ensure!(
            file.access & (PUBLIC | ABSTRACT) == PUBLIC,
            "invalid REST bean"
        );
        let first = self.sites.len();
        let (ctor, types, annotations) = choose(&file)?;
        let class = l.classes.load(name)?;
        let target = MethodRef {
            class: name.into(),
            name: "<init>".into(),
            descriptor: ctor.descriptor.clone(),
        };
        let mut args = Vec::new();
        for (index, (ty, attrs)) in types.iter().zip(&annotations).enumerate() {
            args.push(self.value(class, &target, Some(index as i32), ty, attrs, active, l)?);
        }
        if !args.is_empty()
            && encoded(&file.runtime_member_annotations("<init>", &ctor.descriptor, false)?)
        {
            self.mark_encoded(first);
        }
        let members = self.members(name, active, false, l)?;
        if !root && !file.runtime_annotations(|d| d == ENCODED)?.is_empty() {
            self.mark_encoded(first);
        }
        active.remove(name);
        let constructor = if root && args.is_empty() && members.is_empty() {
            None
        } else {
            let id = l.injection_member_id(class, &target, None)?;
            Some(l.reflect_adapter(id, reflection::Call::Construct))
        };
        Ok(Object {
            constructor,
            args,
            members,
        })
    }
    fn members<R: Read + Seek>(
        &mut self,
        name: &str,
        active: &mut BTreeSet<String>,
        single: bool,
        l: &mut Linker<R>,
    ) -> Result<Vec<(u32, bool, Value)>> {
        let file = l.classes.bean_file(name).context("missing REST resource")?;
        let mut hierarchy = vec![file];
        while let Some(parent) = hierarchy.last().unwrap().super_class.as_deref() {
            if parent == "java/lang/Object" {
                break;
            }
            ensure!(
                !hierarchy.iter().any(|c| c.name == parent),
                "cyclic REST superclass"
            );
            let next = l
                .classes
                .bean_file(parent)
                .context("missing REST superclass")?;
            hierarchy.push(next);
        }
        let mut members = Vec::new();
        for f in hierarchy.iter().rev() {
            for (is_field, access, n, d) in f
                .fields
                .iter()
                .map(|m| (true, m.access, &m.name, &m.descriptor))
                .chain(
                    f.methods
                        .iter()
                        .filter(|m| m.access & SYNTHETIC == 0)
                        .map(|m| (false, m.access, &m.name, &m.descriptor)),
                )
            {
                let attrs = f.runtime_member_annotations(n, d, is_field)?;
                if !injectable(&attrs)
                    || (single
                        && !attrs
                            .iter()
                            .any(|a| a.descriptor == "Ljakarta/ws/rs/core/Context;"))
                {
                    continue;
                }
                ensure!(
                    f.access & PUBLIC != 0 && access & (PUBLIC | STATIC) == PUBLIC,
                    "invalid REST injection member"
                );
                let ty = if is_field {
                    ensure!(access & FINAL == 0, "final REST field");
                    d.as_str()
                } else {
                    let (types, ret) = crate::wasm::dynamic_class::method_signature(d)
                        .context("invalid setter descriptor")?;
                    ensure!(
                        n.starts_with("set") && types.len() == 1 && ret == "V",
                        "invalid REST setter"
                    );
                    types[0]
                };
                let member = MethodRef {
                    class: f.name.clone(),
                    name: n.clone(),
                    descriptor: d.clone(),
                };
                let declaring = l.classes.load(&f.name)?;
                let value = if single {
                    let kind = contexts::kind(ty, &attrs);
                    ensure!(
                        kind <= contexts::APPLICATION && kind != 0,
                        "unsupported singleton context"
                    );
                    self.context_mask |= kind;
                    Value::Slot(i32::from(kind))
                } else {
                    self.value(declaring, &member, None, ty, &attrs, active, l)?
                };
                let id = l.injection_member_id(declaring, &member, None)?;
                let op = if is_field {
                    reflection::Call::Set(None)
                } else {
                    reflection::Call::Invoke
                };
                members.push((l.reflect_adapter(id, op), is_field, value));
            }
        }
        Ok(members)
    }
    fn new<R: Read + Seek>(
        resource: &str,
        file: &ClassFile,
        m: &MethodRef,
        single: bool,
        l: &mut Linker<R>,
    ) -> Result<Self> {
        let (types, _) = crate::wasm::dynamic_class::method_signature(&m.descriptor)
            .context("invalid resource method")?;
        let mut layout = Self {
            context_mask: 0,
            count: types.len() as i32,
            sites: vec![],
            encoded: Default::default(),
            receiver: None,
            beans: vec![],
        };
        let mut active = BTreeSet::new();
        if !single {
            let object = layout.object(resource, &mut active, true, l)?;
            if !object.args.is_empty() || !object.members.is_empty() {
                layout.receiver = Some(object)
            }
        }
        let receiver_end = layout.sites.len();
        for (i, (ty, attrs)) in types
            .iter()
            .zip(
                file.runtime_parameter_annotations(&m.name, &m.descriptor)?
                    .unwrap_or_default(),
            )
            .enumerate()
        {
            if bean(&attrs) {
                let first = layout.sites.len();
                let object = layout.object(owner(ty)?, &mut active, false, l)?;
                if encoded(&attrs) {
                    layout.mark_encoded(first);
                }
                layout.beans.push((i as i32, object));
            }
        }
        // Registration already reads the resource class, method and each
        // site's annotation. A method default must not leak to its receiver.
        if !layout.sites.is_empty() {
            let class = l
                .classes
                .bean_file(resource)
                .context("missing REST resource")?;
            if !class.runtime_annotations(|d| d == ENCODED)?.is_empty() {
                layout.encoded.clear();
            } else if encoded(&file.runtime_member_annotations(&m.name, &m.descriptor, false)?) {
                layout.encoded = (0..receiver_end)
                    .filter(|i| !layout.encoded.contains_key(i))
                    .map(|i| (i, false))
                    .collect();
            }
        }
        Ok(layout)
    }
}

pub(super) struct Shared {
    pub class: u32,
    pub resource: bool,
    pub provider: bool,
    pub members: Option<Vec<(u32, bool, u8)>>,
}
pub(super) struct ProviderConstructor {
    pub class: u32,
    pub contracts: Vec<&'static str>,
    pub adapter: u32,
    pub args: Vec<u8>,
}
pub(in crate::wasm::bytecode) struct Plan {
    pub(super) constructors: Vec<ProviderConstructor>,
    pub(super) client_only: Vec<u32>,
    routes: Rc<Vec<Route>>,
    pub(super) shared: Vec<Shared>,
    pub(super) shared_mask: u8,
}
pub(super) fn routes<R: Read + Seek>(l: &mut Linker<R>) -> Result<Rc<Vec<Route>>> {
    Ok(plan(l)?.routes.clone())
}
pub(super) fn plan<R: Read + Seek>(l: &mut Linker<R>) -> Result<Rc<Plan>> {
    if let Some(routes) = &l.rest_injection {
        return Ok(routes.clone());
    }
    let mut routes = vec![];
    let plan = direct::plan(l);
    let fallback;
    let resources = match plan.as_ref() {
        direct::Dispatch::Known(resources) => resources,
        direct::Dispatch::Reflect => {
            fallback =
                direct::candidates(l, false).context("cannot inspect REST injection sites")?;
            &fallback
        }
    };
    let mut shared = Vec::new();
    let mut shared_mask = 0;
    // A registered class may provide several contracts, and a singleton
    // may be both a provider and a root resource. Plan its setters once.
    let apis = [
        converters::PROVIDER,
        crate::java::compiler::emit::rest::mapper::MAPPER,
        readers::READER,
        writers::WRITER,
        READ,
        WRITE,
        filters::FILTER,
        outgoing::FILTER,
    ]
    .into_iter()
    .filter(|api| l.classes.may_supply_spi(api))
    .collect::<Vec<_>>();
    let (providers, excluded) = contracts::registrations(&apis, "CLIENT", l)?;
    let mut constructors = Vec::new();
    for (name, contracts) in &providers {
        let Some(file) = l.classes.bean_file(name) else {
            continue;
        };
        let Ok((ctor, types, attrs)) =
            crate::wasm::archive_runtime::rest::constructor_with(&file, |ty, a| {
                matches!(contexts::kind(ty, a), 1..=contexts::APPLICATION)
            })
        else {
            continue;
        };
        if types.is_empty() {
            continue;
        }
        let class = l.classes.load(name)?;
        let member = MethodRef {
            class: name.clone(),
            name: "<init>".into(),
            descriptor: ctor.descriptor.clone(),
        };
        let id = l.injection_member_id(class, &member, None)?;
        let args = types
            .iter()
            .zip(&attrs)
            .map(|(ty, a)| contexts::kind(ty, a))
            .collect::<Vec<_>>();
        for bit in &args {
            shared_mask |= *bit;
        }
        constructors.push(ProviderConstructor {
            class,
            contracts: contracts.clone(),
            adapter: l.reflect_adapter(id, reflection::Call::Construct),
            args,
        });
    }
    let names: BTreeSet<_> = resources.iter().map(|r| r.name.as_str()).collect();
    for name in names.iter().copied().chain(
        providers
            .keys()
            .map(String::as_str)
            .filter(|n| !names.contains(n)),
    ) {
        let mut layout = Layout::default();
        let members = match layout.members(name, &mut BTreeSet::new(), true, l) {
            Ok(members) if members.is_empty() => continue,
            Ok(members) => {
                shared_mask |= layout.context_mask;
                Some(
                    members
                        .into_iter()
                        .map(|(adapter, field, value)| {
                            let Value::Slot(bit) = value else {
                                unreachable!()
                            };
                            (adapter, field, bit as u8)
                        })
                        .collect(),
                )
            }
            Err(_) => None,
        };
        shared.push(Shared {
            class: l.classes.load(name)?,
            resource: names.contains(name),
            provider: providers.contains_key(name),
            members,
        });
    }
    for resource in resources {
        for (declaring, m) in &resource.methods {
            let file = l
                .classes
                .bean_file(&m.class)
                .context("missing REST method")?;
            for single in [false, true] {
                // Invalid candidates fail only if explicitly registered.
                let layout = Layout::new(&resource.name, &file, m, single, l).ok();
                if layout
                    .as_ref()
                    .is_some_and(|p| p.receiver.is_none() && p.beans.is_empty())
                {
                    continue;
                }
                routes.push(Route {
                    resource: resource.class,
                    method: l.injection_member_id(*declaring, m, None)?,
                    single,
                    layout,
                });
            }
        }
    }
    let routes = Rc::new(Plan {
        constructors,
        client_only: excluded,
        routes: Rc::new(routes),
        shared,
        shared_mask,
    });
    l.rest_injection = Some(routes.clone());
    Ok(routes)
}

pub(super) fn context_mask<R: Read + Seek>(l: &mut Linker<R>) -> Result<u8> {
    Ok(routes(l)?
        .iter()
        .filter_map(|r| r.layout.as_ref())
        .fold(0, |mask, layout| mask | layout.context_mask))
}

// The registered value is [resource Method, flattened sites, construction ID].
// Keep the old Method-only representation for applications without injection.
pub(super) fn register<R: Read + Seek>(
    single: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    let method = l.classes.load_builtin(builtin(METHOD));
    c.push(Block(BlockType::Result(PAYLOAD)));
    for (i, route) in routes(l)?
        .iter()
        .enumerate()
        .filter(|(_, r)| r.single == single)
    {
        c.extend([LocalGet(11), Call(l.class_mirror(route.resource).1), RefEq]);
        field(method, reflection::MEMBER_ID, 14, c);
        c.extend([I32Const(route.method as i32), I32Eq, I32And, If(E)]);
        if let Some(layout) = &route.layout {
            for i in 0..layout.count {
                c.extend([LocalGet(18), cast(params), I32Const(i), ArrayGet(params)]);
            }
            for (class, m, index) in &layout.sites {
                l.injection_member(*class, m, c)?;
                if let Some(index) = index {
                    c.extend([
                        v(CTOR, "getParameters", PARAMS, l)?,
                        cast(params),
                        I32Const(*index),
                        ArrayGet(params),
                    ]);
                }
            }
            c.extend([
                ArrayNewFixed {
                    array_type_index: objects,
                    array_size: layout.count as u32 + layout.sites.len() as u32,
                },
                LocalSet(18),
                I32Const(i as i32 + 1),
                RefI31,
                Br(1),
            ]);
        } else {
            throw(Builtin::IllegalArgumentException, l, c);
        }
        c.push(End);
    }
    c.extend([
        LocalGet(18),
        cast(params),
        ArrayLen,
        ArrayNewDefault(objects),
        LocalTee(43),
        cast(objects),
        I32Const(0),
        LocalGet(18),
        cast(params),
        I32Const(0),
        LocalGet(18),
        cast(params),
        ArrayLen,
        ArrayCopy {
            array_type_index_src: params,
            array_type_index_dst: objects,
        },
        LocalGet(43),
        LocalSet(18),
        I32Const(0),
        RefI31,
        End,
        LocalSet(43),
        LocalGet(14),
        LocalGet(18),
        LocalGet(43),
        ArrayNewFixed {
            array_type_index: objects,
            array_size: 3,
        },
        LocalSet(43),
    ]);
    Ok(())
}

// Apply exceptions once when building the binding array. Routes without
// scope overrides emit no instructions and need no per-request metadata.
pub(super) fn encoded_sites<R: Read + Seek>(
    single: bool,
    first: i32,
    width: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    for (i, route) in routes(l)?.iter().enumerate() {
        let Some(layout) = &route.layout else {
            continue;
        };
        if route.single != single || layout.encoded.is_empty() {
            continue;
        }
        c.extend([
            LocalGet(43),
            cast(objects),
            I32Const(2),
            ArrayGet(objects),
            I32Const(i as i32 + 1),
            RefI31,
            RefEq,
            If(E),
        ]);
        for (&slot, &raw) in &layout.encoded {
            let position = first + (layout.count + slot as i32) * width + 8;
            c.extend([
                LocalGet(20),
                cast(objects),
                I32Const(position),
                if raw { lit("1", l) } else { NULL },
                ArraySet(objects),
            ]);
        }
        c.push(End);
    }
    Ok(())
}

// Keep type and annotation sources separate for property setters.
pub(super) fn types<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    c.push(LocalGet(19));
    let field_id = l.classes.load_builtin(Builtin::Field);
    l.type_test(field_id, c);
    c.extend([
        If(E),
        LocalGet(19),
        v(FIELD, "getType", "()Ljava/lang/Class;", l)?,
        LocalSet(45),
        LocalGet(19),
        v(FIELD, "getGenericType", "()Ljava/lang/reflect/Type;", l)?,
        LocalSet(46),
        Else,
        LocalGet(19),
    ]);
    let method = l.classes.load_builtin(builtin(METHOD));
    l.type_test(method, c);
    c.extend([
        If(BlockType::Result(PAYLOAD)),
        LocalGet(19),
        v(METHOD, "getParameters", PARAMS, l)?,
        cast(params),
        I32Const(0),
        ArrayGet(params),
        Else,
        LocalGet(19),
        End,
        LocalSet(44),
    ]);
    field(
        l.builtin_instance(Builtin::ReflectParameter),
        crate::wasm::bytecode::reflection::parameters::TYPE,
        44,
        c,
    );
    c.extend([
        LocalSet(45),
        LocalGet(44),
        v(
            PARAM,
            "getParameterizedType",
            "()Ljava/lang/reflect/Type;",
            l,
        )?,
        LocalSet(46),
        End,
    ]);
    Ok(())
}

pub(super) fn unpack<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    for (i, slot) in [(2, 28), (1, 27), (0, 3)] {
        c.extend([LocalGet(3), cast(objects), I32Const(i), ArrayGet(objects)]);
        if i == 2 {
            c.extend([RefCastNonNull(wasm_encoder::HeapType::I31), I31GetU]);
        }
        c.push(LocalSet(slot));
    }
    Ok(())
}

fn value(v: &Value, objects: u32, out: &mut Code, depth: u32) -> u32 {
    match v {
        Value::Slot(i) => {
            out.extend([LocalGet(7), cast(objects), I32Const(*i), ArrayGet(objects)]);
            depth
        }
        Value::Bean(bean) => {
            let max = construct(bean, objects, out, depth);
            out.push(LocalGet(depth));
            max
        }
    }
}
fn construct(obj: &Object, objects: u32, c: &mut Code, slot: u32) -> u32 {
    let mut max = slot + 1;
    c.push(NULL);
    for arg in &obj.args {
        max = max.max(value(arg, objects, c, slot + 1));
    }
    c.extend([
        ArrayNewFixed {
            array_type_index: objects,
            array_size: obj.args.len() as u32,
        },
        Call(obj.constructor.expect("injected constructor")),
        LocalSet(slot),
    ]);
    for (adapter, is_field, input) in &obj.members {
        c.push(LocalGet(slot));
        max = max.max(value(input, objects, c, slot + 1));
        if !is_field {
            c.push(ArrayNewFixed {
                array_type_index: objects,
                array_size: 1,
            });
        }
        c.push(Call(*adapter));
        if !is_field {
            c.push(Drop);
        }
    }
    max
}
pub(super) fn instantiate<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<u32> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let mut max = 32;
    // Many routes use the same receiver and bean layout. Emit each once,
    // in first-use order, and dispatch by the registration ID in one jump.
    let routes = routes(l)?;
    let mut layouts = indexmap::IndexSet::new();
    let mut labels = vec![None];
    for route in routes.iter() {
        labels.push(
            route
                .layout
                .as_ref()
                .map(|layout| layouts.insert_full(layout).0 as u32),
        );
    }
    let count = layouts.len() as u32;
    if count == 0 {
        return Ok(0);
    }
    let labels: Vec<_> = labels
        .into_iter()
        .map(|label| label.unwrap_or(count))
        .collect();
    for _ in 0..=count {
        c.push(Block(E));
    }
    c.extend([LocalGet(28), BrTable(labels.into(), count)]);
    for (index, layout) in layouts.into_iter().enumerate() {
        c.push(End);
        if let Some(receiver) = &layout.receiver {
            max = max.max(construct(receiver, objects, c, 32));
            c.extend([LocalGet(32), LocalSet(4)]);
        }
        for (pos, bean) in &layout.beans {
            max = max.max(construct(bean, objects, c, 32));
            c.extend([
                LocalGet(7),
                cast(objects),
                I32Const(*pos),
                LocalGet(32),
                ArraySet(objects),
            ]);
        }
        if !layout.sites.is_empty() {
            c.extend([
                I32Const(layout.count),
                ArrayNewDefault(objects),
                LocalTee(32),
                cast(objects),
                I32Const(0),
                LocalGet(7),
                cast(objects),
                I32Const(0),
                I32Const(layout.count),
                ArrayCopy {
                    array_type_index_src: objects,
                    array_type_index_dst: objects,
                },
                LocalGet(32),
                LocalSet(7),
            ]);
        }
        if index + 1 < count as usize {
            c.push(Br(count - index as u32 - 1));
        }
    }
    c.push(End);
    Ok(max - 32)
}
