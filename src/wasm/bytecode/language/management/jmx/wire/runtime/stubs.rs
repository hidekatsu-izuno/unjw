//! JDK static stubs use the JRMP hash of the interface method's modified UTF-8 name and descriptor.
use super::*;

pub(super) fn forward<R: Read + Seek>(
    class: u32,
    owner: Class,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let interface = l.classes.load_builtin(wire(owner));
    let method = l.proxy_method_object(
        class,
        interface,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: desc.into(),
        },
    )?;
    let signature = format!("{name}{desc}");
    debug_assert!(signature.is_ascii());
    let mut encoded = (signature.len() as u16).to_be_bytes().to_vec();
    encoded.extend_from_slice(signature.as_bytes());
    let digest = unjw_crypto::sha1(&[&encoded])?;
    let hash = i64::from_le_bytes(digest[..8].try_into().unwrap());
    let (mut args, mut result) = desc[1..]
        .split_once(')')
        .context("RMI stub method descriptor")?;
    let mut next = 1;
    exceptions::open_catch(c);
    field(class, 0, 0, c);
    c.extend([LocalGet(0), Call(method)]);
    if args.is_empty() {
        c.push(RefNull(NULL_REF));
    } else {
        while !args.is_empty() {
            c.push(LocalGet(next));
            if let Type::Primitive(primitive) = Type::parse(&mut args, l)? {
                c.push(Call(l.wrapper_factory(primitive)));
            }
            next += 1;
        }
        c.push(ArrayNewFixed {
            array_type_index: l.classes.load("[Ljava/lang/Object;")?,
            array_size: next - 1,
        });
    }
    c.extend([
        I64Const(hash),
        Call(virtual_call(
            rmi::builtin(rmi::Class::RemoteRef),
            "invoke",
            "(Ljava/rmi/Remote;Ljava/lang/reflect/Method;[Ljava/lang/Object;J)Ljava/lang/Object;",
            l,
        )?),
    ]);
    match Type::parse(&mut result, l)? {
        Type::Reference(target) => l.checked_cast(target, next, c),
        Type::Primitive(Primitive::Void) => c.push(Drop),
        Type::Primitive(primitive) => {
            let wrapper = l.classes.load_builtin(Builtin::Wrapper(primitive));
            c.push(LocalSet(next));
            nonnull(next, l, c);
            c.push(LocalGet(next));
            l.checked_cast(wrapper, next, c);
            c.extend([
                cast(wrapper),
                StructGet {
                    struct_type_index: wrapper,
                    field_index: 0,
                },
            ]);
        }
    }
    c.push(Return);
    exceptions::close_catch(c);
    c.push(LocalSet(next));
    let declared = checked(owner.name(), name, desc).unwrap_or_default();
    for exception in std::iter::once("java/lang/RuntimeException").chain(declared.iter().copied()) {
        let target = l.classes.load(exception)?;
        c.push(LocalGet(next));
        l.type_test(target, c);
        c.extend([
            If(BlockType::Empty),
            LocalGet(next),
            Throw(exceptions::TAG),
            End,
        ]);
    }
    let exception = l.classes.load_builtin(Builtin::Exception);
    c.push(LocalGet(next));
    l.type_test(exception, c);
    let (unexpected, init) = collections::constructor(
        class,
        rmi::builtin(rmi::Class::UnexpectedException),
        "(Ljava/lang/String;Ljava/lang/Exception;)V",
        l,
    )?;
    c.extend([
        If(BlockType::Empty),
        StructNewDefault(unexpected),
        LocalTee(next + 1),
        Call(word("undeclared checked exception", l)),
        LocalGet(next),
        Call(init),
        LocalGet(next + 1),
        Throw(exceptions::TAG),
        End,
        LocalGet(next),
        Throw(exceptions::TAG),
    ]);
    Ok(vec![PAYLOAD; 2])
}
