//! CDI constructor, business-method and lifecycle interception. The contextual instance owns its
//! interceptors. Each invocation owns a separate, reentrant proceed cursor.
use super::*;
use crate::java::classfile::RuntimeAnnotation;
use crate::wasm::bytecode::{
    documents::{cast, field},
    reflection::Type,
};
use deployment::injection::{Lifecycle, Stage};
mod context;
pub(super) mod direct;

type Key = (String, String);
#[derive(Clone)]
struct Chain {
    instance: u32,
    bindings: Rc<[RuntimeAnnotation]>,
    stages: Vec<(u32, MethodRef)>,
}
#[derive(Clone)]
pub(super) struct Invocation {
    chain: Chain,
    target: Endpoint,
}

#[derive(Clone)]
enum Endpoint {
    Executable(MethodRef, u32),
    Lifecycle(Vec<u32>),
}
#[derive(Default)]
pub(super) struct Plans {
    beans: HashMap<u32, HashMap<Key, Chain>>,
    direct: direct::Plans,
    // Declaration -> (generated subclass, delegate interface). The actual
    // delegate varies per injection and never belongs in the class cache.
    decorators: HashMap<u32, (u32, u32)>,
    // Normal-scope proxy -> (decorated interface, next client factory).
    clients: HashMap<u32, (u32, u32)>,
    pub(super) contexts: HashMap<u32, Invocation>,
}

impl<R: Read + Seek> Linker<R> {
    pub(in crate::wasm::bytecode) fn prepare_decorator(
        &mut self,
        parent: u32,
        delegate: u32,
    ) -> Result<()> {
        if self.interception.decorators.contains_key(&parent) {
            return Ok(());
        }
        // Only abstract methods from the decorated contract may be supplied
        // by the container. Ignore declarations overridden in a subclass.
        let mut seen = HashSet::new();
        for owner in self.classes.ancestors(parent) {
            let Some(file) = self.classes.file(owner) else {
                continue;
            };
            for method in &file.methods {
                if method.access & (STATIC | PRIVATE) != 0
                    || !seen.insert((method.name.clone(), method.descriptor.clone()))
                    || method.access & ABSTRACT == 0
                {
                    continue;
                }
                let reference = MethodRef {
                    class: self.classes.name(delegate).into(),
                    name: method.name.clone(),
                    descriptor: method.descriptor.clone(),
                };
                ensure!(
                    self.find_method(delegate, &reference, false)
                        .is_ok_and(|m| m.access & (STATIC | PRIVATE) == 0),
                    "abstract decorator method {}.{}{} is not a delegate method",
                    self.classes.name(owner),
                    method.name,
                    method.descriptor
                );
            }
        }
        let class = self.classes.define_decorator(parent, 1);
        self.interception
            .decorators
            .insert(parent, (class, delegate));
        Ok(())
    }

    pub(in crate::wasm::bytecode) fn decorator_class(&self, parent: u32) -> Option<u32> {
        self.interception.decorators.get(&parent).map(|pair| pair.0)
    }

    // Called only after ordinary virtual lookup found no concrete method.
    pub(super) fn decorator_target(
        &mut self,
        receiver: u32,
        reference: &MethodRef,
    ) -> Result<Option<u32>> {
        if self.interception.decorators.is_empty() {
            return Ok(None);
        }
        let binding = self.classes.ancestors(receiver).find_map(|class| {
            let parent = self.classes.parent(class)?;
            let &(subclass, interface) = self.interception.decorators.get(&parent)?;
            (class == subclass).then_some((parent, subclass, interface))
        });
        let Some((parent, subclass, interface)) = binding else {
            return Ok(None);
        };
        let target = MethodRef {
            class: self.classes.name(interface).into(),
            name: reference.name.clone(),
            descriptor: reference.descriptor.clone(),
        };
        if !self
            .find_method(interface, &target, false)
            .is_ok_and(|m| m.access & (STATIC | PRIVATE) == 0)
        {
            return Ok(None);
        }
        let invoke = self.virtual_call(parent, &target, true)?.0;
        Ok(Some(
            self.request(Task::DecoratorInvoke(subclass, invoke, target)),
        ))
    }

    pub(in crate::wasm::bytecode) fn register_decorated_client(
        &mut self,
        proxy: u32,
        interface: u32,
        next: u32,
    ) {
        self.interception.clients.insert(proxy, (interface, next));
    }

    pub(super) fn decorated_client_target(
        &mut self,
        proxy: u32,
        factory: u32,
        call: &VirtualCall,
    ) -> Result<Option<(u32, u32)>> {
        let Some(&(interface, next)) = self.interception.clients.get(&proxy) else {
            return Ok(None);
        };
        let target = MethodRef {
            class: self.classes.name(interface).into(),
            name: call.method.name.clone(),
            descriptor: call.method.descriptor.clone(),
        };
        if self
            .find_method(interface, &target, false)
            .is_ok_and(|m| m.access & (STATIC | PRIVATE) == 0 && m.owner != OBJECT)
        {
            // Invoke the interface on the actual decorator, not the class
            // method on the externally visible bean proxy.
            let method = self.virtual_call(interface, &target, true)?.0;
            Ok(Some((factory, method)))
        } else {
            // A method outside this decorator's contract belongs to the
            // next layer. It may in turn implement another decorated type.
            Ok(Some((next, self.request(Task::Virtual(call.clone())))))
        }
    }

    pub(in crate::wasm::bytecode) fn intercepted_bean(
        &mut self,
        class: u32,
        proxy: Option<u32>,
        stages: Vec<Stage>,
        constructor: (&MethodRef, u32),
        post: &mut Vec<u32>,
        pre: &mut Vec<u32>,
    ) -> Result<(u32, Vec<W<'static>>, Option<u32>)> {
        if stages.is_empty() {
            return Ok((class, vec![], None));
        }
        let instance = self.classes.define_intercepted_bean(
            class,
            stages
                .iter()
                .map(|s| s.factory)
                .collect::<HashSet<_>>()
                .len(),
        );
        self.allocated.insert(instance);
        let mut phases = HashMap::new();
        let mut factories = HashMap::new();
        let mut attach = Vec::new();
        let methods = self
            .interception
            .beans
            .entry(proxy.unwrap_or(instance))
            .or_default();
        for Stage {
            factory,
            callback,
            targets,
            lifecycle,
            bindings,
        } in stages
        {
            let next = factories.len();
            let index = *factories.entry(factory).or_insert_with(|| {
                let index = self.classes.field_index(instance, next);
                attach.extend([
                    W::LocalGet(2),
                    cast(instance),
                    W::LocalGet(2),
                    W::RefNull(NULL_REF),
                    W::Call(factory),
                    W::StructSet {
                        struct_type_index: instance,
                        field_index: index,
                    },
                ]);
                index
            });
            if let Some(phase) = lifecycle {
                phases
                    .entry(phase)
                    .or_insert_with(|| Chain {
                        instance,
                        bindings,
                        stages: Vec::new(),
                    })
                    .stages
                    .push((index, callback));
                continue;
            }
            for target in targets {
                methods
                    .entry(target.key)
                    .or_insert_with(|| Chain {
                        instance,
                        bindings: target.bindings,
                        stages: Vec::new(),
                    })
                    .stages
                    .push((index, callback.clone()));
            }
        }
        // Keep injection and dependent cleanup outside the interceptor chain.
        // Even beans without lifecycle methods may have lifecycle interceptors.
        for (phase, callbacks) in [
            (Lifecycle::PostConstruct, post),
            (Lifecycle::PreDestroy, pre),
        ] {
            if let Some(chain) = phases.remove(&phase) {
                let ctx = context_class(
                    class,
                    Invocation {
                        chain,
                        target: Endpoint::Lifecycle(std::mem::take(callbacks)),
                    },
                    self,
                )?;
                callbacks.push(self.request(Task::LifecycleInvoke(ctx)));
            }
        }
        let wrapper = if let Some(chain) = phases.remove(&Lifecycle::AroundConstruct) {
            let ctx = context_class(
                class,
                Invocation {
                    chain,
                    target: Endpoint::Executable(constructor.0.clone(), constructor.1),
                },
                self,
            )?;
            Some(self.request(Task::LifecycleInvoke(ctx)))
        } else {
            None
        };
        Ok((instance, attach, wrapper))
    }

    // A default is a business method only if normal lookup would invoke
    // this declaration. Account for class overrides and re-abstraction.
    pub(in crate::wasm::bytecode) fn inherits_default(
        &self,
        class: u32,
        owner: u32,
        name: &str,
        descriptor: &str,
    ) -> bool {
        let reference = MethodRef {
            class: self.classes.name(class).into(),
            name: name.into(),
            descriptor: descriptor.into(),
        };
        if self
            .classes
            .ancestors(class)
            .any(|id| self.declared_method(id, &reference).is_some())
        {
            return false;
        }
        let candidates = self.inherited_interface_methods(class, &reference, false);
        self.default_method(&candidates)
            .is_ok_and(|slot| slot.owner == owner)
    }

    pub(super) fn intercept_method(
        &mut self,
        class: u32,
        method: u32,
        reference: &MethodRef,
    ) -> u32 {
        if self.interception.beans.get(&class).is_some_and(|methods| {
            methods.contains_key(&(reference.name.clone(), reference.descriptor.clone()))
        }) {
            self.request(Task::AroundInvoke(class, method, reference.clone()))
        } else {
            method
        }
    }
}

fn signature<R: Read + Seek>(r: &MethodRef, l: &mut Linker<R>) -> Result<Signature> {
    let mut sig = l.signature(&r.descriptor)?;
    sig.params.insert(0, Value::Ref(OBJECT));
    Ok(sig)
}

fn parameters<R: Read + Seek>(r: &MethodRef, l: &mut Linker<R>) -> Result<Vec<Type>> {
    let mut params = r.descriptor[1..]
        .split_once(')')
        .context("missing method parameters")?
        .0;
    let mut types = vec![];
    while !params.is_empty() {
        types.push(Type::parse(&mut params, l)?);
    }
    Ok(types)
}

pub(super) fn around<R: Read + Seek>(
    class: u32,
    method: u32,
    r: &MethodRef,
    l: &mut Linker<R>,
) -> Result<Definition> {
    let chain = l.interception.beans[&class][&(r.name.clone(), r.descriptor.clone())].clone();
    let owner = l.classes.parent(chain.instance).unwrap();
    let mut target = r.clone();
    target.class = l.classes.name(owner).to_owned();
    let ctx = context_class(
        owner,
        Invocation {
            chain,
            target: Endpoint::Executable(target, method),
        },
        l,
    )?;
    wrapper(ctx, l)
}

fn context_class<R: Read + Seek>(
    owner: u32,
    invocation: Invocation,
    l: &mut Linker<R>,
) -> Result<u32> {
    let interface = l.classes.load("jakarta/interceptor/InvocationContext")?;
    let ctx = l
        .classes
        .define_lambda(owner, vec![interface], &[Value::Ref(OBJECT); 3]);
    l.allocated.insert(ctx);
    l.interception.contexts.insert(ctx, invocation);
    Ok(ctx)
}

pub(super) fn wrapper<R: Read + Seek>(ctx: u32, l: &mut Linker<R>) -> Result<Definition> {
    let invocation = &l.interception.contexts[&ctx];
    let owner = l.classes.parent(invocation.chain.instance).unwrap();
    let constructing =
        matches!(&invocation.target,Endpoint::Executable(r,_) if r.name == CONSTRUCTOR);
    let (sig, types) = match invocation.target.clone() {
        Endpoint::Executable(r, _) => (signature(&r, l)?, parameters(&r, l)?),
        Endpoint::Lifecycle(_) => (
            Signature {
                params: vec![Value::Ref(OBJECT)],
                result: None,
            },
            Vec::new(),
        ),
    };
    let proceed = l.request(Task::InvocationContext(
        ctx,
        MethodRef {
            class: "jakarta/interceptor/InvocationContext".into(),
            name: "proceed".into(),
            descriptor: "()Ljava/lang/Object;".into(),
        },
    ));
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let ints = l.classes.load("[I")?;
    let map = l.allocate(owner, "java/util/HashMap")?;
    let ctor = MethodRef {
        class: "java/util/HashMap".into(),
        name: CONSTRUCTOR.into(),
        descriptor: "()V".into(),
    };
    let init = l
        .construct(owner, &ctor, map, map)?
        .context("missing context data constructor")?;
    let temp = sig.params.len() as u32;
    let mut code = vec![W::LocalGet(0)];
    for (i, ty) in types.into_iter().enumerate() {
        code.push(W::LocalGet(i as u32 + 1));
        if let Type::Primitive(p) = ty {
            code.push(W::Call(l.wrapper_factory(p)));
        }
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: temp - 1,
        },
        W::Call(l.initialize(map)),
        l.new_object(map),
        W::LocalTee(temp),
        W::Call(init),
        W::LocalGet(temp),
    ]);
    // The hidden receiver holds the allocated object. Only publish it through
    // state[2] after the selected Java constructor has returned successfully.
    if constructing {
        code.push(W::RefNull(NULL_REF));
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: if constructing { 3 } else { 2 },
        },
        W::I32Const(1),
        W::ArrayNewDefault(ints),
        W::StructNew(ctx),
    ]);
    if constructing {
        code.push(W::LocalTee(temp));
    }
    code.push(W::Call(proceed));
    match sig.result {
        None => code.push(W::Drop),
        Some(Value::Ref(id)) => l.checked_cast(id, temp, &mut code),
        _ => {
            let Endpoint::Executable(r, _) = &l.interception.contexts[&ctx].target else {
                unreachable!()
            };
            let primitive = Primitive::of(*r.descriptor.as_bytes().last().unwrap()).unwrap();
            code.push(W::Call(l.unbox_injection(primitive)));
        }
    }
    if constructing {
        constructed(ctx, temp, array, &mut code);
        code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(
            l.exception(Builtin::CreationException),
        ));
        code.push(W::End);
    }
    code.push(W::End);
    Ok(Definition::Method(sig, Body::new([PAYLOAD], code)))
}

fn constructed(ctx: u32, local: u32, array: u32, code: &mut Vec<W<'static>>) {
    field(ctx, 1, local, code);
    code.extend([cast(array), W::I32Const(2), W::ArrayGet(array)]);
}

pub(super) fn invoke<R: Read + Seek>(
    ctx: u32,
    r: &MethodRef,
    l: &mut Linker<R>,
) -> Result<Definition> {
    let invocation = l.interception.contexts[&ctx].clone();
    let sig = signature(r, l)?;
    if r.name != "proceed" {
        return Ok(Definition::Method(
            sig,
            context::emit(ctx, r, &invocation, l)?,
        ));
    }
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let ints = l.classes.load("[I")?;
    let mut code = vec![];
    field(ctx, 2, 0, &mut code);
    code.extend([
        cast(ints),
        W::I32Const(0),
        W::ArrayGet(ints),
        W::LocalSet(1),
    ]);
    let cursor = |advance: bool, c: &mut Vec<W<'static>>| {
        field(ctx, 2, 0, c);
        c.extend([
            cast(ints),
            W::I32Const(0),
            W::LocalGet(1),
            W::I32Const(advance as i32),
            W::I32Add,
            W::ArraySet(ints),
        ]);
    };
    for (i, (index, callback)) in invocation.chain.stages.into_iter().enumerate() {
        let void = callback.descriptor.ends_with(")V");
        let function = l.request(Task::Method(callback));
        code.extend([
            W::LocalGet(1),
            W::I32Const(i as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        cursor(true, &mut code);
        exceptions::open_catch(&mut code);
        field(ctx, 0, 0, &mut code);
        code.extend([
            cast(invocation.chain.instance),
            W::StructGet {
                struct_type_index: invocation.chain.instance,
                field_index: index,
            },
            W::LocalGet(0),
            W::Call(function),
        ]);
        if void {
            code.push(W::RefNull(NULL_REF));
        }
        cursor(false, &mut code);
        code.push(W::Return);
        exceptions::close_catch(&mut code);
        cursor(false, &mut code);
        code.extend([W::Throw(TAG), W::End]);
    }
    let (target, method) = match invocation.target {
        Endpoint::Executable(target, method) => (target, method),
        Endpoint::Lifecycle(callbacks) => {
            for callback in callbacks {
                field(ctx, 0, 0, &mut code);
                code.push(W::Call(callback));
            }
            code.extend([W::RefNull(NULL_REF), W::End]);
            return Ok(Definition::Method(sig, Body::new([ValType::I32], code)));
        }
    };
    if target.name == CONSTRUCTOR {
        constructed(ctx, 0, array, &mut code);
        code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(
            l.exception(Builtin::IllegalStateException),
        ));
        code.push(W::End);
    }
    field(ctx, 0, 0, &mut code);
    for (i, ty) in parameters(&target, l)?.into_iter().enumerate() {
        field(ctx, 1, 0, &mut code);
        code.extend([
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            cast(array),
            W::I32Const(i as i32),
            W::ArrayGet(array),
        ]);
        match ty {
            Type::Primitive(p) => code.push(W::Call(l.unbox_injection(p))),
            Type::Reference(id) => l.checked_cast(id, 2, &mut code),
        }
    }
    code.push(W::Call(method));
    if target.name == CONSTRUCTOR {
        field(ctx, 1, 0, &mut code);
        code.extend([cast(array), W::I32Const(2)]);
        field(ctx, 0, 0, &mut code);
        code.push(W::ArraySet(array));
    }
    if let Some(p) = Primitive::of(target.descriptor.split_once(')').unwrap().1.as_bytes()[0]) {
        if p == Primitive::Void {
            code.push(W::RefNull(NULL_REF))
        } else {
            code.push(W::Call(l.wrapper_factory(p)))
        }
    }
    code.push(W::End);
    Ok(Definition::Method(
        sig,
        Body::new([ValType::I32, PAYLOAD], code),
    ))
}
