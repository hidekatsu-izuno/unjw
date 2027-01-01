//! Public contracts used by application-defined JSP tags.
use super::{Class, Class::*, Op, emit::virtual_method, page_error};
use crate::wasm::bytecode::{
    documents::virtual_call,
    exceptions::Builtin,
    link::{Linker, NULL_REF},
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W};

runtime_methods! {
    [pub(super) fn] class, name, descriptor => Op;
    (PageEl, "getELResolver", "()Ljakarta/el/ELResolver;") => Op::Field(6),
    (TagContext, "evaluatedExpression", "()V") => Op::TagContextCall,
    (TagContext, "setStrictEL", "(Ljava/lang/Boolean;)V") => Op::StoreFields {start:4,count:1},
    (PageEl, "getFunctionMapper", "()Ljakarta/el/FunctionMapper;") => Op::PageElCall,
    (PageFunctions, "resolveFunction", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/reflect/Method;") => Op::Null,
    (PageEl, "getVariableMapper", "()Ljakarta/el/VariableMapper;") => Op::PageElCall,
    (PageVariables, "resolveVariable", "(Ljava/lang/String;)Ljakarta/el/ValueExpression;") => Op::PageElCall,
    (PageVariables, "setVariable", "(Ljava/lang/String;Ljakarta/el/ValueExpression;)Ljakarta/el/ValueExpression;") => Op::PageElCall,
    (PageResolver, "getValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Op::PageElCall,
    (PageResolver, "getType", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;") => Op::PageElCall,
    (PageResolver, "setValue", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V") => Op::PageElCall,
    (PageResolver, "isReadOnly", "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z") => Op::PageElCall,
    (PageResolver, "getCommonPropertyType", "(Ljakarta/el/ELContext;Ljava/lang/Object;)Ljava/lang/Class;") => Op::PageElCall,
    (TagContext, "pushBody", "()Ljakarta/servlet/jsp/tagext/BodyContent;" | "(Ljava/io/Writer;)Ljakarta/servlet/jsp/JspWriter;") => Op::TagContextCall,
    (TagContext, "popBody", "()Ljakarta/servlet/jsp/JspWriter;") => Op::TagContextCall,
    (TagContext, "runClassic", "(Ljakarta/servlet/jsp/tagext/Tag;Ljakarta/servlet/jsp/tagext/JspFragment;)V") => Op::TagContextCall,
    (TagContext, "runCaptured", "(Ljava/io/Writer;Ljakarta/servlet/jsp/tagext/Tag;Ljakarta/servlet/jsp/tagext/JspFragment;)V") => Op::TagContextCall,
    (TagContext, "capture", "(Ljakarta/servlet/jsp/tagext/SimpleTag;Ljava/io/Writer;)V") => Op::RenderFragment,
    (TagContext, "<init>", "(Ljava/util/Map;Ljava/util/Map;)V") => Op::StoreFields {start:0,count:2},
    (JspContext | PageContext | JspFragment | SimpleTagSupport, "<init>", "()V") => Op::Noop,
    (JspContext, "setAttribute", "(Ljava/lang/String;Ljava/lang/Object;)V" | "(Ljava/lang/String;Ljava/lang/Object;I)V") => Op::Abstract,
    (JspContext, "getAttribute" | "findAttribute", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::Abstract,
    (JspContext, "getAttribute", "(Ljava/lang/String;I)Ljava/lang/Object;") => Op::Abstract,
    (JspContext, "removeAttribute", "(Ljava/lang/String;)V" | "(Ljava/lang/String;I)V") => Op::Abstract,
    (JspContext, "getAttributesScope", "(Ljava/lang/String;)I") => Op::Abstract,
    (JspContext, "getAttributeNamesInScope", "(I)Ljava/util/Enumeration;") => Op::Abstract,
    (JspContext, "getOut", "()Ljakarta/servlet/jsp/JspWriter;") => Op::Abstract,
    (JspContext, "getELContext", "()Ljakarta/el/ELContext;") => Op::Abstract,
    (JspContext, "pushBody", "(Ljava/io/Writer;)Ljakarta/servlet/jsp/JspWriter;") => Op::Null,
    (JspContext, "popBody", "()Ljakarta/servlet/jsp/JspWriter;") => Op::Null,
    (PageContext, "initialize", "(Ljakarta/servlet/Servlet;Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljava/lang/String;ZIZ)V") => Op::Abstract,
    (PageContext | Tag, "release", "()V") => Op::Abstract,
    (PageContext, "getSession", "()Ljakarta/servlet/http/HttpSession;") => Op::Abstract,
    (PageContext, "getPage", "()Ljava/lang/Object;") => Op::Abstract,
    (PageContext, "getRequest", "()Ljakarta/servlet/ServletRequest;") => Op::Abstract,
    (PageContext, "getResponse", "()Ljakarta/servlet/ServletResponse;") => Op::Abstract,
    (PageContext, "getException", "()Ljava/lang/Exception;") => Op::Abstract,
    (PageContext, "getServletConfig", "()Ljakarta/servlet/ServletConfig;") => Op::Abstract,
    (PageContext, "getServletContext", "()Ljakarta/servlet/ServletContext;") => Op::Abstract,
    (PageContext, "forward" | "include", "(Ljava/lang/String;)V") => Op::Abstract,
    (PageContext, "include", "(Ljava/lang/String;Z)V") => Op::Abstract,
    (PageContext, "handlePageException", "(Ljava/lang/Exception;)V" | "(Ljava/lang/Throwable;)V") => Op::Abstract,
    (PageContext, "pushBody", "()Ljakarta/servlet/jsp/tagext/BodyContent;") => Op::Null,
    (PageContext, "getErrorData", "()Ljakarta/servlet/jsp/ErrorData;") => Op::PageError(page_error::Action::ContextData),
    (Tag, "setPageContext", "(Ljakarta/servlet/jsp/PageContext;)V") => Op::Abstract,
    (Tag, "setParent", "(Ljakarta/servlet/jsp/tagext/Tag;)V") => Op::Abstract,
    (Tag, "getParent", "()Ljakarta/servlet/jsp/tagext/Tag;") => Op::Abstract,
    (Tag, "doStartTag" | "doEndTag", "()I") => Op::Abstract,
    (IterationTag, "doAfterBody", "()I") => Op::Abstract,
    (BodyTag, "setBodyContent", "(Ljakarta/servlet/jsp/tagext/BodyContent;)V") => Op::Abstract,
    (BodyTag, "doInitBody", "()V") => Op::Abstract,
    (TryCatchFinally, "doCatch", "(Ljava/lang/Throwable;)V") => Op::Abstract,
    (TryCatchFinally, "doFinally", "()V") => Op::Abstract,
    (DynamicAttributes, "setDynamicAttribute", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V") => Op::Abstract,
    (CompiledFragment, "<init>", "(Lunjw/internal/TagContext;)V") => Op::StoreFields {start:0,count:1},
    (CompiledFragment, "getJspContext", "()Ljakarta/servlet/jsp/JspContext;") => Op::Field(0),
    (CompiledFragment, "invoke", "(Ljava/io/Writer;)V") => Op::RenderFragment,
    (CompiledFragment, "render", "(Ljakarta/servlet/jsp/JspWriter;)V") => Op::Abstract,
    (TextFragment, "<init>", "(Ljakarta/servlet/jsp/JspContext;Ljava/lang/String;)V") => Op::StoreFields {start:0,count:2},
    (TextFragment, "invoke", "(Ljava/io/Writer;)V") => Op::RenderTextFragment,
    (TextFragment, "getJspContext", "()Ljakarta/servlet/jsp/JspContext;") => Op::Field(0),
    (JspFragment, "invoke", "(Ljava/io/Writer;)V") => Op::Abstract,
    (JspFragment, "getJspContext", "()Ljakarta/servlet/jsp/JspContext;") => Op::Abstract,
    (SimpleTag, "doTag", "()V") => Op::Abstract,
    (SimpleTag, "getParent", "()Ljakarta/servlet/jsp/tagext/JspTag;") => Op::Abstract,
    (SimpleTag, "setParent", "(Ljakarta/servlet/jsp/tagext/JspTag;)V") => Op::Abstract,
    (SimpleTag, "setJspContext", "(Ljakarta/servlet/jsp/JspContext;)V") => Op::Abstract,
    (SimpleTag, "setJspBody", "(Ljakarta/servlet/jsp/tagext/JspFragment;)V") => Op::Abstract,
    (SimpleTagSupport, "doTag", "()V") => Op::Noop,
    (SimpleTagSupport, "getParent", "()Ljakarta/servlet/jsp/tagext/JspTag;") => Op::Field(0),
    (SimpleTagSupport, "getJspContext", "()Ljakarta/servlet/jsp/JspContext;") => Op::Field(1),
    (SimpleTagSupport, "getJspBody", "()Ljakarta/servlet/jsp/tagext/JspFragment;") => Op::Field(2),
    (SimpleTagSupport, "setParent", "(Ljakarta/servlet/jsp/tagext/JspTag;)V") => Op::StoreFields {start:0,count:1},
    (SimpleTagSupport, "setJspContext", "(Ljakarta/servlet/jsp/JspContext;)V") => Op::StoreFields {start:1,count:1},
    (SimpleTagSupport, "setJspBody", "(Ljakarta/servlet/jsp/tagext/JspFragment;)V") => Op::StoreFields {start:2,count:1},
    (TagSupport | BodyTagSupport, "<init>", "()V") => Op::Noop,
    (TagSupport, "findAncestorWithClass", "(Ljakarta/servlet/jsp/tagext/Tag;Ljava/lang/Class;)Ljakarta/servlet/jsp/tagext/Tag;") => Op::TagAncestor,
    (TagSupport, "setId", "(Ljava/lang/String;)V") => Op::StoreFields {start:0,count:1},
    (TagSupport, "getId", "()Ljava/lang/String;") => Op::Field(0),
    (TagSupport, "setPageContext", "(Ljakarta/servlet/jsp/PageContext;)V") => Op::StoreFields {start:1,count:1},
    (TagSupport, "setParent", "(Ljakarta/servlet/jsp/tagext/Tag;)V") => Op::StoreFields {start:2,count:1},
    (TagSupport, "getParent", "()Ljakarta/servlet/jsp/tagext/Tag;") => Op::Field(2),
    (TagSupport, "setValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Op::ClassicTag,
    (TagSupport, "getValue", "(Ljava/lang/String;)Ljava/lang/Object;") => Op::ClassicTag,
    (TagSupport, "removeValue", "(Ljava/lang/String;)V") => Op::ClassicTag,
    (TagSupport, "getValues", "()Ljava/util/Enumeration;") => Op::ClassicTag,
    (TagSupport | BodyTagSupport, "release", "()V") => Op::ClassicTag,
    (TagSupport | BodyTagSupport, "doAfterBody", "()I") => Op::Number(0),
    (TagSupport | BodyTagSupport, "doEndTag", "()I") => Op::Number(6),
    (TagSupport, "doStartTag", "()I") => Op::Number(0),
    (BodyTagSupport, "doStartTag", "()I") => Op::Number(2),
    (BodyTagSupport, "doInitBody", "()V") => Op::Noop,
    (BodyTagSupport, "setBodyContent", "(Ljakarta/servlet/jsp/tagext/BodyContent;)V") => Op::StoreFields {start:4,count:1},
    (BodyTagSupport, "getBodyContent", "()Ljakarta/servlet/jsp/tagext/BodyContent;") => Op::Field(4),
    (BodyTagSupport, "getPreviousOut", "()Ljakarta/servlet/jsp/JspWriter;") => Op::ClassicTag,
    (TagAdapter, "<init>", "(Ljakarta/servlet/jsp/tagext/SimpleTag;)V") => Op::AdaptTag,
    (TagAdapter, "getAdaptee", "()Ljakarta/servlet/jsp/tagext/JspTag;") => Op::Field(0),
    (TagAdapter, "getParent", "()Ljakarta/servlet/jsp/tagext/Tag;") => Op::AdaptTag,
    (TagAdapter, "setPageContext", "(Ljakarta/servlet/jsp/PageContext;)V") => Op::AdaptTag,
    (TagAdapter, "setParent", "(Ljakarta/servlet/jsp/tagext/Tag;)V") => Op::AdaptTag,
    (TagAdapter, "doStartTag" | "doEndTag", "()I") => Op::AdaptTag,
    (TagAdapter, "release", "()V") => Op::AdaptTag,
    (SimpleTagSupport, "findAncestorWithClass", "(Ljakarta/servlet/jsp/tagext/JspTag;Ljava/lang/Class;)Ljakarta/servlet/jsp/tagext/JspTag;") => Op::TagAncestor,
}

// Only the abstract context methods need concrete implementations.
fn context_methods() -> impl Iterator<Item = (&'static str, &'static str)> {
    [JspContext, PageContext].into_iter().flat_map(|owner| {
        operation_signatures(owner)
            .filter(move |&(name, desc)| matches!(operation(owner, name, desc), Some(Op::Abstract)))
    })
}

pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
    operation_signatures(class).chain(
        (class == TagContext)
            .then(context_methods)
            .into_iter()
            .flatten(),
    )
}

pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Op> {
    operation(class, name, descriptor).or_else(|| {
        (class == TagContext && context_methods().any(|pair| pair == (name, descriptor)))
            .then_some(Op::TagContextCall)
    })
}

pub(super) fn ancestor<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let instance = virtual_call(Builtin::Class, "isInstance", "(Ljava/lang/Object;)Z", l)?;
    let classic = l.classes.builtin(class) == Some(Builtin::Servlet(TagSupport));
    let tag = l
        .classes
        .load_builtin(Builtin::Servlet(if classic { Tag } else { JspTag }));
    let adapter = l.classes.load_builtin(Builtin::Servlet(TagAdapter));
    c.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::Call(l.class_mirror(tag).1),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Class,
            "isAssignableFrom",
            "(Ljava/lang/Class;)Z",
            l,
        )?),
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::Class, "isInterface", "()Z", l)?),
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::Loop(BlockType::Empty),
    ]);
    for (api, descriptor) in [
        (SimpleTag, "()Ljakarta/servlet/jsp/tagext/JspTag;"),
        (Tag, "()Ljakarta/servlet/jsp/tagext/Tag;"),
    ] {
        if classic && api == SimpleTag {
            continue;
        }
        let ty = l.classes.load_builtin(Builtin::Servlet(api));
        c.extend([
            W::Call(l.class_mirror(ty).1),
            W::LocalGet(0),
            W::Call(instance),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_method(class, api, "getParent", descriptor, l)?),
            W::LocalSet(0),
        ]);
        if !classic {
            c.extend([
                W::LocalGet(0),
                W::RefTestNonNull(wasm_encoder::HeapType::Concrete(adapter)),
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(virtual_method(
                    class,
                    TagAdapter,
                    "getAdaptee",
                    "()Ljakarta/servlet/jsp/tagext/JspTag;",
                    l,
                )?),
                W::LocalSet(0),
                W::End,
            ]);
        }
        c.extend([
            W::LocalGet(1),
            W::LocalGet(0),
            W::Call(instance),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Return,
            W::End,
            W::Br(1),
            W::End,
        ]);
    }
    c.extend([W::End, W::RefNull(NULL_REF)]);
    Ok(())
}

// Classic tags can inspect a simple parent but cannot run its lifecycle.
pub(super) fn adapter<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<wasm_encoder::ValType>> {
    use super::emit::{cast, get, set};
    use crate::wasm::bytecode::{
        concat::word,
        exceptions::{self, PAYLOAD},
    };
    match name {
        "<init>" => {
            c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::IllegalArgumentException),
            ));
            c.extend([
                W::End,
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                set(class, 0),
            ]);
        }
        "getParent" => {
            let instance = virtual_call(Builtin::Class, "isInstance", "(Ljava/lang/Object;)Z", l)?;
            let tag = l.classes.load_builtin(Builtin::Servlet(Tag));
            let simple = l.classes.load_builtin(Builtin::Servlet(SimpleTag));
            // Cache even an absent parent, matching the first lookup.
            c.extend(get(class, 2, 0));
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            c.extend(get(class, 0, 0));
            c.extend([
                W::Call(virtual_method(
                    class,
                    SimpleTag,
                    "getParent",
                    "()Ljakarta/servlet/jsp/tagext/JspTag;",
                    l,
                )?),
                W::LocalTee(1),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Call(l.class_mirror(tag).1),
                W::LocalGet(1),
                W::Call(instance),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::Call(l.class_mirror(simple).1),
                W::LocalGet(1),
                W::Call(instance),
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::ClassCastException),
            ));
            c.extend([
                W::End,
                W::LocalGet(1),
                W::RefNull(NULL_REF),
                W::I32Const(0),
                W::StructNew(l.builtin_instance(Builtin::Servlet(TagAdapter))),
                W::LocalSet(1),
                W::End,
                W::LocalGet(0),
                cast(class),
                W::LocalGet(1),
                set(class, 1),
                W::End,
                W::LocalGet(0),
                cast(class),
                W::I32Const(1),
                set(class, 2),
                W::End,
            ]);
            c.extend(get(class, 1, 0));
            return Ok(vec![PAYLOAD]);
        }
        _ => exceptions::throw_new_with_message(
            l.exception(Builtin::UnsupportedOperationException),
            W::Call(word(
                &format!("Illegal to invoke {name}() on TagAdapter wrapper"),
                l,
            )),
            c,
        ),
    }
    Ok(vec![])
}

pub(super) fn classic<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<wasm_encoder::ValType>> {
    use super::emit::{cast, get, set};
    use crate::{
        java::classfile::MethodRef,
        wasm::bytecode::{
            collections::Class as Collection, exceptions::PAYLOAD, instant::static_call,
        },
    };
    use anyhow::Context;
    let map = Builtin::Collections(Collection::Map);
    let mut locals = vec![];
    if name == "getPreviousOut" {
        c.extend(get(class, 4, 0));
        c.push(W::Call(virtual_method(
            class,
            BodyContent,
            "getEnclosingWriter",
            "()Ljakarta/servlet/jsp/JspWriter;",
            l,
        )?));
        return Ok(locals);
    }
    // The initial absence of the map is observable through getValues().
    c.extend(get(class, 3, 0));
    c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    match name {
        "setValue" => {
            let ty = Builtin::Collections(Collection::ConcurrentHashMap);
            let id = l.builtin_instance(ty);
            let ctor = l
                .construct(
                    class,
                    &MethodRef {
                        class: ty.name().into(),
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    },
                    id,
                    id,
                )?
                .context("tag value map constructor")?;
            locals.push(PAYLOAD);
            c.extend([
                W::StructNewDefault(id),
                W::LocalTee(3),
                W::Call(ctor),
                W::LocalGet(0),
                cast(class),
                W::LocalGet(3),
                set(class, 3),
            ]);
        }
        "release" => {
            c.push(W::Else);
            c.extend(get(class, 3, 0));
            c.extend([W::Call(virtual_call(map, "clear", "()V", l)?), W::End]);
            // release() keeps pageContext until the next setPageContext.
            for slot in [0, 2, 3, 4] {
                if slot == 4 && l.classes.builtin(class) != Some(Builtin::Servlet(BodyTagSupport)) {
                    continue;
                }
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::RefNull(NULL_REF),
                    set(class, slot),
                ]);
            }
            return Ok(locals);
        }
        "removeValue" => c.push(W::Return),
        _ => c.extend([W::RefNull(NULL_REF), W::Return]),
    }
    c.push(W::End);
    c.extend(get(class, 3, 0));
    match name {
        "setValue" => c.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(virtual_call(
                map,
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::Drop,
        ]),
        "getValue" | "removeValue" => {
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    map,
                    if name == "getValue" { "get" } else { "remove" },
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
            ]);
            if name == "removeValue" {
                c.push(W::Drop);
            }
        }
        "getValues" => c.extend([
            W::Call(virtual_call(map, "keySet", "()Ljava/util/Set;", l)?),
            W::Call(static_call(
                class,
                Builtin::Collections(Collection::Collections),
                "enumeration",
                "(Ljava/util/Collection;)Ljava/util/Enumeration;",
                l,
            )?),
        ]),
        _ => unreachable!(),
    }
    Ok(locals)
}
