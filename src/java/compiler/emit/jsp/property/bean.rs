//! Standard JSP bean actions. The caller selects a scope and the compiler
//! resolves wildcard bindings from the application's known bean types.
use super::*;

pub(in super::super) fn lookup_bean(
    id: &str,
    scope: Scope,
    class: Option<&str>,
    ty: &str,
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
) -> Result<()> {
    h.properties
        .receivers
        .declare(id, scope, class.unwrap_or(ty));
    let key = Box::new(Value::Literal(id.into()));
    let lookup = match scope {
        Scope::Page => Value::PageAttribute(key),
        Scope::Request => Value::Attribute(key),
        Scope::Session => Value::SessionAttribute(key),
        Scope::Application => Value::ApplicationAttribute(key),
    };
    lookup.emit_raw(pool, code, h)?;
    code.indexed(0xc0, pool.class(ty)?, 1, 1)?;
    Ok(())
}

// A useBean action checks only the specified scope. Its body initializes
// a newly created instance, after publishing it in that scope.
pub(in super::super) fn use_bean(
    id: &str,
    scope: Scope,
    class: Option<&str>,
    ty: &str,
    body: &[Part],
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
    locals: &[Type],
    max: &mut u16,
    sink: Sink,
) -> Result<()> {
    lookup_bean(id, scope, class, ty, pool, code, h)?;
    let saved = h.script_beans.get(id).copied();
    if let Some(slot) = saved {
        code.op(&[0x59], 1, 2)?;
        code.local(0x3a, slot, 1, 0)?;
    }
    code.op(&[0xc6, 0, 8], 1, 0)?;
    let found = jump(code)?;
    frame(code, locals);
    if let Some(class) = class {
        code.indexed(0xbb, pool.class(class)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        code.indexed(0xb7, pool.member(10, class, "<init>", "()V")?, 1, 0)?;
        code.indexed(0xc0, pool.class(ty)?, 1, 1)?;
        let slot = saved.unwrap_or(u16::try_from(locals.len())?);
        *max = (*max).max(slot + 1);
        code.local(0x3a, slot, 1, 0)?;
        h.variable(
            pool,
            code,
            locals,
            id,
            Some(scope),
            Some(&Value::Saved(slot)),
        )?;
        render(pool, code, h, body, locals, max, sink)?;
    } else {
        let ex = "java/lang/InstantiationException";
        code.indexed(0xbb, pool.class(ex)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        literal(pool, code, &format!("bean {id} not found within scope"))?;
        code.indexed(
            0xb7,
            pool.member(10, ex, "<init>", "(Ljava/lang/String;)V")?,
            2,
            0,
        )?;
        code.op(&[0xbf], 1, 0)?;
    }
    code.patch_jump(found, found + 1, code.position())?;
    frame(code, locals);
    code.op(&[0], 0, 0)
}

pub(in super::super) fn parameter(
    id: &str,
    key: &str,
    param: &str,
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
    locals: &[Type],
    max: &mut u16,
) -> Result<()> {
    let slot = u16::try_from(locals.len())?;
    let mut state = locals.to_vec();
    state.push(Type::Object(pool.class(STRING)?));
    Value::Parameter(Box::new(Value::Literal(param.into()))).emit_raw(pool, code, h)?;
    code.local(0x3a, slot, 1, 0)?;
    code.local(0x19, slot, 0, 1)?;
    code.op(&[0xc7, 0, 8], 1, 0)?;
    let missing = jump(code)?;
    frame(code, &state);
    code.local(0x19, slot, 0, 1)?;
    code.indexed(0xb6, pool.member(10, STRING, "isEmpty", "()Z")?, 1, 1)?;
    code.op(&[0x99, 0, 8], 1, 0)?;
    let empty = jump(code)?;
    frame(code, &state);
    set_jsp(id, key, &Value::Saved(slot), pool, code, h)?;
    *max = (*max).max(slot + 1);
    for branch in [missing, empty] {
        code.patch_jump(branch, branch + 1, code.position())?;
    }
    frame(code, locals);
    code.op(&[0], 0, 0)
}

const BIND: &str = "(Ljava/lang/Object;Ljakarta/servlet/http/HttpServletRequest;)V";
pub(in super::super) fn parameters(
    id: &str,
    owner: &str,
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
) -> Result<()> {
    h.lookup_identifier(pool, code, id, false)?;
    code.op(&[0x2b], 0, 1)?;
    let bindings = &mut h.properties.bindings;
    let index = bindings.len();
    let name = bindings
        .entry(owner.into())
        .or_insert_with(|| format!("bindParameters{index}"));
    code.indexed(0xb8, pool.member(10, h.name, name, BIND)?, 2, 0)
}

// Bind only the statically named bean hierarchy. Setter side effects follow
// the request's enumeration order, not the order in the class file.
pub(in super::super) fn emit_parameters(
    beans: &Beans,
    pool: &mut Pool,
    h: &mut Helpers<'_>,
) -> Result<()> {
    for (owner, name) in std::mem::take(&mut h.properties.bindings) {
        let hierarchy = beans.hierarchy(&owner)?;
        let mut code = Code::default();
        let enumeration = "java/util/Enumeration";
        let mut locals = [OBJECT, REQ, enumeration]
            .into_iter()
            .map(|n| pool.class(n).map(Type::Object))
            .collect::<Result<Vec<_>>>()?;
        code.op(&[0x2b], 0, 1)?;
        interface(
            &mut code,
            pool.member(11, REQ, "getParameterNames", "()Ljava/util/Enumeration;")?,
            1,
            1,
        )?;
        code.op(&[0x4d], 1, 0)?;
        let next = code.position();
        frame(&mut code, &locals);
        code.op(&[0x2c], 0, 1)?;
        interface(
            &mut code,
            pool.member(11, enumeration, "hasMoreElements", "()Z")?,
            1,
            1,
        )?;
        code.op(&[0x9a, 0, 4], 1, 0)?;
        code.op(&[0xb1], 0, 0)?;
        frame(&mut code, &locals);
        code.op(&[0x2c], 0, 1)?;
        interface(
            &mut code,
            pool.member(11, enumeration, "nextElement", "()Ljava/lang/Object;")?,
            1,
            1,
        )?;
        code.indexed(0xc0, pool.class(STRING)?, 1, 1)?;
        code.op(&[0x4e], 1, 0)?;
        locals.push(Type::Object(pool.class(STRING)?));
        for ((write, key), list) in &beans.accessors {
            if !write {
                continue;
            }
            let Some(accessor) = hierarchy
                .iter()
                .find_map(|class| list.iter().find(|a| a.owner == *class))
            else {
                continue;
            };
            code.op(&[0x2d], 0, 1)?;
            literal(pool, &mut code, key)?;
            code.indexed(
                0xb6,
                pool.member(10, STRING, "equals", "(Ljava/lang/Object;)Z")?,
                2,
                1,
            )?;
            code.op(&[0x9a, 0, 8], 1, 0)?;
            let miss = jump(&mut code)?;
            frame(&mut code, &locals);
            code.op(&[0x2b, 0x2d], 0, 2)?;
            let array = accessor.ty.starts_with('[');
            let (method, desc, ty) = if array {
                (
                    "getParameterValues",
                    "(Ljava/lang/String;)[Ljava/lang/String;",
                    "[Ljava/lang/String;",
                )
            } else {
                (
                    "getParameter",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    STRING,
                )
            };
            interface(&mut code, pool.member(11, REQ, method, desc)?, 2, 1)?;
            code.local(0x3a, 4, 1, 0)?;
            locals.push(Type::Object(pool.class(ty)?));
            code.local(0x19, 4, 0, 1)?;
            code.op(&[0xc7, 0, 8], 1, 0)?;
            let absent = jump(&mut code)?;
            code.patch_jump(absent, absent + 1, next)?;
            frame(&mut code, &locals);
            if !array {
                code.local(0x19, 4, 0, 1)?;
                code.indexed(0xb6, pool.member(10, STRING, "isEmpty", "()Z")?, 1, 1)?;
                code.op(&[0x99, 0, 8], 1, 0)?;
                let empty = jump(&mut code)?;
                code.patch_jump(empty, empty + 1, next)?;
                frame(&mut code, &locals);
            }
            code.op(&[0x2a], 0, 1)?;
            code.indexed(0xc0, pool.class(&accessor.owner)?, 1, 1)?;
            let kind = tag_function::Kind(accessor.ty.clone());
            kind.emit(&Value::Saved(4), pool, &mut code, h)?;
            code.indexed(
                0xb6,
                pool.member(10, &accessor.owner, &accessor.name, &accessor.descriptor)?,
                1 + kind.slots(),
                0,
            )?;
            let done = jump(&mut code)?;
            code.patch_jump(done, done + 1, next)?;
            locals.pop();
            code.patch_jump(miss, miss + 1, code.position())?;
            frame(&mut code, &locals);
        }
        let unknown = jump(&mut code)?;
        code.patch_jump(unknown, unknown + 1, next)?;
        let mut member = method(&name, code, 5)?;
        member.descriptor = BIND.into();
        member.access = PRIVATE | STATIC;
        h.methods.push(member);
    }
    Ok(())
}
