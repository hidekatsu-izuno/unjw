//! Snapshot a resource-only Application once, before dispatching any request.
use super::super::classfile::Member;
use super::*;
use crate::java::classfile::{FINAL, PUBLIC, STATIC};

const HOLDER: &str = "unjw/rest/Registration";
const SET: &str = "java/util/HashSet";

pub(crate) fn registration(
    application: &str,
    resources: &BTreeMap<String, usize>,
    conflicts: &BTreeMap<(usize, usize), String>,
    lifetimes: Option<&BTreeMap<usize, Lifetime>>,
    release: u16,
) -> Result<(&'static str, Vec<u8>)> {
    let mut pool = Pool::default();
    let mut code = Code::default();
    let mut fields = vec![];
    let mut methods = vec![];
    // Copy before looking up classes. Applications may retain and mutate
    // their original Set, or implement contains() with custom semantics.
    for class in [SET, application] {
        code.indexed(0xbb, pool.class(class)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
    }
    code.indexed(0xb7, pool.member(10, application, "<init>", "()V")?, 1, 0)?;
    if lifetimes.is_some() {
        code.op(&[0x59], 1, 2)?;
        code.local(0x3a, 4, 1, 0)?;
    }
    code.indexed(
        0xb6,
        pool.member(10, application, "getClasses", "()Ljava/util/Set;")?,
        1,
        1,
    )?;
    code.indexed(
        0xb7,
        pool.member(10, SET, "<init>", "(Ljava/util/Collection;)V")?,
        2,
        0,
    )?;
    code.op(&[0x4b], 1, 0)?;
    if lifetimes.is_some() {
        methods.push(collect_instances(&mut pool)?);
        code.op(&[0x2a], 0, 1)?;
        code.local(0x19, 4, 0, 1)?;
        code.indexed(
            0xb6,
            pool.member(10, application, "getSingletons", "()Ljava/util/Set;")?,
            1,
            1,
        )?;
        code.indexed(0xb8, pool.member(10, HOLDER, "collect", COLLECT)?, 2, 1)?;
        code.local(0x3a, 4, 1, 0)?;
    }
    for (method, desc, store) in [("size", "()I", 0x3c), ("isEmpty", "()Z", 0x3d)] {
        code.op(&[0x2a], 0, 1)?;
        code.indexed(0xb6, pool.member(10, SET, method, desc)?, 1, 1)?;
        code.op(&[store], 1, 0)?;
    }
    let contains = pool.member(10, SET, "contains", "(Ljava/lang/Object;)Z")?;
    for (class, id) in resources {
        let name = format!("enabled{id}");
        fields.push(validation::field(&name, "Z", PUBLIC | STATIC | FINAL));
        code.op(&[0x2a], 0, 1)?;
        code.indexed(0x13, pool.class(class)?, 0, 1)?;
        code.indexed(0xb6, contains, 2, 1)?;
        code.op(&[0x3e], 1, 0)?;
        // Count only actual registrations. An empty set enables discovery.
        code.op(&[0x1b, 0x1d, 0x64, 0x3c], 0, 0)?;
        code.op(&[0x1c, 0x1d, 0x80], 0, 1)?;
        code.indexed(0xb3, pool.member(9, HOLDER, &name, "Z")?, 1, 0)?;
    }
    code.op(&[0x1b], 0, 1)?;
    let mut locals = vec![
        VerificationType::Object(pool.class(SET)?),
        VerificationType::Integer,
        VerificationType::Integer,
    ];
    if lifetimes.is_some() {
        locals.extend([
            VerificationType::Top,
            VerificationType::Object(pool.class(MAP)?),
        ]);
    }
    let reject = |pool: &mut Pool, code: &mut Code, message: &str| {
        emit_if(code, &locals, 0x9a, 1, |c| fail(pool, c, message))
    };
    reject(
        &mut pool,
        &mut code,
        "REST Application selected an unsupported resource or provider",
    )?;
    if let Some(lifetimes) = lifetimes {
        for (class, id) in resources {
            let Some(&lifetime) = lifetimes.get(id) else {
                continue;
            };
            code.local(0x19, 4, 0, 1)?;
            code.indexed(0x13, pool.class(class)?, 0, 1)?;
            code.indexed(
                0xb6,
                pool.member(10, MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;")?,
                2,
                1,
            )?;
            if lifetime == Lifetime::Request {
                emit_if(&mut code, &locals, 0xc7, 1, |c| {
                    fail(&mut pool, c, "REST singleton cannot use request injection")
                })?;
                continue;
            }
            let desc = format!("L{class};");
            let name = format!("instance{id}");
            fields.push(validation::field(&name, &desc, PUBLIC | STATIC | FINAL));
            let field = pool.member(9, HOLDER, &name, &desc)?;
            code.indexed(0xc0, pool.class(class)?, 1, 1)?;
            code.indexed(0xb3, field, 1, 0)?;
            if lifetime == Lifetime::Instance {
                enabled(&mut pool, &mut code, *id)?;
                code.indexed(0xb2, field, 0, 1)?;
                code.indexed(0xc1, pool.class(class)?, 1, 1)?;
                code.op(&[0x04], 0, 1)?;
                code.op(&[0x82], 2, 1)?;
                code.op(&[0x7e], 2, 1)?;
                reject(
                    &mut pool,
                    &mut code,
                    "REST resource requires a registered instance",
                )?;
            }
        }
    }
    for (&(a, b), message) in conflicts {
        enabled(&mut pool, &mut code, a)?;
        enabled(&mut pool, &mut code, b)?;
        code.op(&[0x7e], 2, 1)?;
        reject(&mut pool, &mut code, message)?;
    }
    code.op(&[0xb1], 0, 0)?;
    let mut init = validation::field("<clinit>", "()V", STATIC);
    init.body = Some(code.body(if lifetimes.is_some() { 5 } else { 4 }, vec![], vec![])?);
    methods.push(init);
    Ok((
        HOLDER,
        finish_class(pool, HOLDER, "java/lang/Object", release, &fields, &methods)?,
    ))
}

pub(super) fn enabled(pool: &mut Pool, code: &mut Code, id: usize) -> Result<()> {
    code.indexed(
        0xb2,
        pool.member(9, HOLDER, &format!("enabled{id}"), "Z")?,
        0,
        1,
    )
}

pub(super) fn any_enabled(
    pool: &mut Pool,
    code: &mut Code,
    ids: &std::collections::BTreeSet<usize>,
) -> Result<()> {
    for (i, &id) in ids.iter().enumerate() {
        enabled(pool, code, id)?;
        if i != 0 {
            code.op(&[0x80], 2, 1)?;
        }
    }
    Ok(())
}

pub(super) fn guarded_methods(
    pool: &mut Pool,
    name: &str,
    ids: &std::collections::BTreeSet<usize>,
) -> Result<Vec<Member>> {
    let mut init = Code::default();
    init.op(&[0x2a], 0, 1)?;
    init.indexed(0xb7, pool.member(10, HTTP, "<init>", "()V")?, 1, 0)?;
    enabled(pool, &mut init, *ids.first().unwrap())?;
    init.op(&[0x57, 0xb1], 1, 0)?;
    let mut service = Code::default();
    let locals = [name, REQ, RES]
        .into_iter()
        .map(|s| pool.class(s).map(VerificationType::Object))
        .collect::<Result<Vec<_>>>()?;
    any_enabled(pool, &mut service, ids)?;
    emit_if(&mut service, &locals, 0x99, 1, |c| status(pool, c, 404))?;
    service.op(&[0x2a, 0x2b, 0x2c], 0, 3)?;
    service.indexed(
        0xb7,
        pool.member(10, HTTP, "service", super::super::servlet::SERVICE)?,
        3,
        0,
    )?;
    service.op(&[0xb1], 0, 0)?;
    Ok(vec![
        method("<init>", init, 1)?,
        method("service", service, 3)?,
    ])
}

const MAP: &str = "java/util/HashMap";
const COLLECT: &str = "(Ljava/util/HashSet;Ljava/util/Set;)Ljava/util/HashMap;";

fn fail(pool: &mut Pool, code: &mut Code, message: &str) -> Result<()> {
    let error = "java/lang/IllegalStateException";
    code.indexed(0xbb, pool.class(error)?, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    literal(pool, code, message)?;
    code.indexed(
        0xb7,
        pool.member(10, error, "<init>", "(Ljava/lang/String;)V")?,
        2,
        0,
    )?;
    code.op(&[0xbf], 1, 0)
}

// Union the class and instance selections before deciding whether the
// application requested discovery. Keep just the objects in typed fields.
fn collect_instances(pool: &mut Pool) -> Result<Member> {
    let mut c = Code::default();
    c.indexed(0xbb, pool.class(MAP)?, 0, 1)?;
    c.op(&[0x59], 1, 2)?;
    c.indexed(0xb7, pool.member(10, MAP, "<init>", "()V")?, 1, 0)?;
    c.op(&[0x4d], 1, 0)?;
    c.op(&[0x2b], 0, 1)?;
    interface(
        &mut c,
        pool.member(11, "java/util/Set", "iterator", "()Ljava/util/Iterator;")?,
        1,
        1,
    )?;
    c.op(&[0x4e], 1, 0)?;
    let locals = [SET, "java/util/Set", MAP, "java/util/Iterator"]
        .into_iter()
        .map(|s| pool.class(s).map(VerificationType::Object))
        .collect::<Result<Vec<_>>>()?;
    let start = c.position();
    c.add_frames(vec![StackMap {
        offset: start,
        locals: locals.clone(),
        stack: vec![],
    }]);
    c.op(&[0x2d], 0, 1)?;
    interface(
        &mut c,
        pool.member(11, "java/util/Iterator", "hasNext", "()Z")?,
        1,
        1,
    )?;
    emit_if(&mut c, &locals, 0x99, 1, |c| {
        c.op(&[0x2c], 0, 1)?;
        c.op(&[0xb0], 1, 0)
    })?;
    c.op(&[0x2d], 0, 1)?;
    interface(
        &mut c,
        pool.member(11, "java/util/Iterator", "next", "()Ljava/lang/Object;")?,
        1,
        1,
    )?;
    c.local(0x3a, 4, 1, 0)?;
    c.op(&[0x2c], 0, 1)?;
    c.local(0x19, 4, 0, 1)?;
    c.indexed(
        0xb6,
        pool.member(10, "java/lang/Object", "getClass", "()Ljava/lang/Class;")?,
        1,
        1,
    )?;
    c.op(&[0x59], 1, 2)?;
    c.op(&[0x2a], 0, 1)?;
    c.op(&[0x5f], 2, 2)?;
    c.indexed(
        0xb6,
        pool.member(10, SET, "add", "(Ljava/lang/Object;)Z")?,
        2,
        1,
    )?;
    c.op(&[0x57], 1, 0)?;
    c.local(0x19, 4, 0, 1)?;
    c.indexed(
        0xb6,
        pool.member(
            10,
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        )?,
        3,
        1,
    )?;
    emit_if(&mut c, &locals, 0xc7, 1, |c| {
        fail(pool, c, "multiple REST singletons of the same class")
    })?;
    let back = c.position();
    c.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
    c.patch_jump(back, back + 1, start)?;
    let mut method =
        validation::field("collect", COLLECT, crate::java::classfile::PRIVATE | STATIC);
    method.body = Some(c.body(5, vec![], vec![])?);
    Ok(method)
}

pub(super) fn receiver(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    next: &mut u16,
    endpoint: &Endpoint,
) -> Result<()> {
    let class = &endpoint.resource.class;
    let id = endpoint.registration.unwrap();
    code.indexed(
        0xb2,
        pool.member(9, HOLDER, &format!("instance{id}"), &format!("L{class};"))?,
        0,
        1,
    )?;
    if endpoint.lifetime == Lifetime::Either {
        let slot = *next;
        *next += 1;
        code.local(0x3a, slot, 1, 0)?;
        locals.push(VerificationType::Object(pool.class(class)?));
        code.local(0x19, slot, 0, 1)?;
        emit_if(code, locals, 0xc6, 1, |c| {
            c.indexed(0xbb, pool.class(class)?, 0, 1)?;
            c.op(&[0x59], 1, 2)?;
            c.indexed(0xb7, pool.member(10, class, "<init>", "()V")?, 1, 0)?;
            c.local(0x3a, slot, 1, 0)
        })?;
        code.local(0x19, slot, 0, 1)?;
    }
    Ok(())
}
