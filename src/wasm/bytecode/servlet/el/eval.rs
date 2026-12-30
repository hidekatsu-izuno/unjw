//! Runtime evaluator for EL AST nodes, l-value operations, and MethodExpression dispatch.
use super::{dynamic::*, *};
use crate::wasm::bytecode::{
    boxing::Primitive,
    concat::word,
    documents::{throw, virtual_call_from},
};

const EVAL_CLS: Builtin = Builtin::Servlet(ElEval);
const INDEX_CLS: Builtin = Builtin::Servlet(ElIndex);
const RESOLVER: Builtin = Builtin::Servlet(ElResolver);
const VALUE_EXPR: Builtin = Builtin::Servlet(ElValueExpression);
const METHOD_EXPR: Builtin = Builtin::Servlet(ElMethodExpression);
const LAMBDA: Builtin = Builtin::Servlet(ElLambdaExpression);
const EL_CLASS: Builtin = Builtin::Servlet(ElClass);
const STR: Builtin = Builtin::String;
const SB: Builtin = Builtin::StringBuilder;
const EVAL_DESC: &str = "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;)Ljava/lang/Object;";
const CONVERT: &str = "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Action {
    Eval,
    EvalMessage,
    EvalComposite,
    EvalIdent,
    EvalProperty,
    EvalMethodCall,
    EvalCall,
    EvalFunc,
    InvokeStatic,
    EvalArgs,
    EvalList,
    EvalSet,
    EvalMap,
    SetTarget,
    IsReadOnly,
    GetType,
    GetValueRef,
    InvokeMethod,
    GetMethodInfo,
    GetMethodRef,
}

fn node_field(node_ty: u32, field: u32, local: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(local),
        cast(node_ty),
        W::StructGet {
            struct_type_index: node_ty,
            field_index: field,
        },
    ]);
}

fn call_eval<R: Read + Seek>(
    class: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<u32> {
    static_call(class, EVAL_CLS, name, desc, l)
}

fn emit_eval_child<R: Read + Seek>(
    class: u32,
    node_ty: u32,
    field: u32,
    node_local: u32,
    ctx_local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    node_field(node_ty, field, node_local, c);
    c.extend([
        W::LocalGet(ctx_local),
        W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
    ]);
    Ok(())
}

// Jakarta Validation exposes formatter.format only. Inspect both AST nodes
// before evaluating any argument. Nested terms use the same restricted
// evaluator, including the format pattern itself.
fn message_format<R: Read + Seek>(
    class: u32,
    node: u32,
    recurse: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let empty = BlockType::Empty;
    c.extend([
        W::LocalGet(2),
        W::I32Const(NODE_METHOD_CALL),
        W::I32Eq,
        W::If(empty),
    ]);
    for (field, kind, name) in [(1, NODE_IDENT, "formatter"), (2, NODE_LITERAL, "format")] {
        node_field(node, field, 0, c);
        c.push(W::LocalSet(3));
        node_field(node, 0, 3, c);
        c.extend([W::I32Const(kind), W::I32Ne, W::If(empty)]);
        throw(Builtin::Servlet(ElException), l, c);
        c.extend([W::End, W::Call(word(name, l))]);
        node_field(node, 1, 3, c);
        c.extend([W::Call(l.string_equals()), W::I32Eqz, W::If(empty)]);
        throw(Builtin::Servlet(ElException), l, c);
        c.push(W::End);
    }
    // 2 = vararg count, 3 = AST list, 4 = result array, 5 = index, 6 = pattern.
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let get_arg = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?;
    node_field(node, 3, 0, c);
    c.extend([
        W::LocalTee(3),
        W::Call(virtual_call(LIST, "size", "()I", l)?),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(2),
        W::I32Const(0),
        W::I32LtS,
        W::If(empty),
    ]);
    throw(Builtin::Servlet(ElException), l, c);
    c.extend([
        W::End,
        W::LocalGet(3),
        W::I32Const(0),
        W::Call(get_arg),
        W::LocalGet(1),
        W::Call(recurse),
        W::LocalSet(6),
        W::LocalGet(2),
        W::ArrayNewDefault(array),
        W::LocalSet(4),
        W::Block(empty),
        W::Loop(empty),
        W::LocalGet(5),
        W::LocalGet(2),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(4),
        cast(array),
        W::LocalGet(5),
        W::LocalGet(3),
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(5),
        W::Call(get_arg),
        W::LocalGet(1),
        W::Call(recurse),
        W::ArraySet(array),
        W::Br(0),
        W::End,
        W::End,
    ]);
    // Evaluate all arguments before checking the pattern, including
    // nested calls and getters with observable side effects.
    let string = l.classes.load_builtin(STR);
    c.push(W::LocalGet(6));
    l.type_test(string, c);
    c.extend([W::I32Eqz, W::If(empty)]);
    throw(Builtin::Servlet(ElException), l, c);
    c.push(W::End);
    let standard = l.classes.load_builtin(Builtin::Servlet(ElStandardContext));
    c.extend(get(standard, 1, 1));
    c.extend([
        W::LocalGet(6),
        W::LocalGet(4),
        W::Call(static_call(
            class,
            STR,
            "format",
            "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
            l,
        )?),
        W::Return,
        W::End,
    ]);
    Ok(())
}

fn emit_set_resolved<R: Read + Seek>(
    ctx_local: u32,
    val: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(ctx_local),
        W::I32Const(val),
        W::Call(virtual_call(CONTEXT, "setPropertyResolved", "(Z)V", l)?),
    ]);
    Ok(())
}

fn emit_is_resolved<R: Read + Seek>(
    ctx_local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(ctx_local),
        W::Call(virtual_call(CONTEXT, "isPropertyResolved", "()Z", l)?),
    ]);
    Ok(())
}

fn emit_get_resolver<R: Read + Seek>(
    ctx_local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(ctx_local),
        W::Call(virtual_call(
            CONTEXT,
            "getELResolver",
            "()Ljakarta/el/ELResolver;",
            l,
        )?),
    ]);
    Ok(())
}

fn emit_resolve_member<R: Read + Seek>(
    class: u32,
    node_ty: u32,
    base_local: u32,
    name_local: u32,
    member_local: u32,
    args_local: u32,
    param_types_local: u32,
    ctx_local: u32,
    with_args: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // Evaluates node.a -> base_local, node.b.toString() -> name_local, optionally node.c -> args_local,
    // then finds Method -> member_local (throws PropertyNotFoundException / MethodNotFoundException).
    emit_eval_child(class, node_ty, 1, 0, ctx_local, l, c)?;
    c.extend([
        W::LocalTee(base_local),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
    c.push(W::End);
    emit_eval_child(class, node_ty, 2, 0, ctx_local, l, c)?;
    c.extend([
        W::LocalTee(name_local),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
    c.extend([
        W::End,
        W::LocalGet(name_local),
        W::Call(virtual_call(
            Builtin::Object,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(name_local),
    ]);
    let el_class_ty = l.classes.load_builtin(EL_CLASS);
    if with_args {
        node_field(node_ty, 3, 0, c);
        c.extend([
            W::LocalGet(ctx_local),
            W::Call(call_eval(
                class,
                "evalArgs",
                "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;",
                l,
            )?),
            W::LocalSet(args_local),
            W::LocalGet(base_local),
            W::RefTestNonNull(HeapType::Concrete(el_class_ty)),
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::LocalGet(base_local),
            W::Call(virtual_call(EL_CLASS, "getKlass", "()Ljava/lang/Class;", l)?),
            W::LocalGet(name_local),
            W::LocalGet(args_local),
            W::Call(static_call(
                class,
                INDEX_CLS,
                "findStaticMember",
                "(ZLjava/lang/Class;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::LocalSet(member_local),
            W::Else,
            W::LocalGet(ctx_local),
            W::LocalGet(base_local),
            W::LocalGet(name_local),
            W::LocalGet(args_local),
            W::Call(static_call(
                class,
                INDEX_CLS,
                "findBeanMethod",
                "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/reflect/Method;",
                l,
            )?),
            W::LocalSet(member_local),
            W::End,
            W::LocalGet(member_local),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::Servlet(ElMethodNotFoundException)),
            W::LocalGet(name_local),
            c,
        );
        c.push(W::End);
    } else {
        c.push(W::Block(BlockType::Empty));
        exceptions::open_catch(c);
        c.extend([
            W::LocalGet(base_local),
            W::RefTestNonNull(HeapType::Concrete(el_class_ty)),
            W::If(BlockType::Empty),
            W::LocalGet(base_local),
            W::Call(virtual_call(EL_CLASS, "getKlass", "()Ljava/lang/Class;", l)?),
            W::LocalGet(name_local),
            W::LocalGet(param_types_local),
            W::Call(virtual_call(
                Builtin::Class,
                "getMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                l,
            )?),
            W::LocalTee(member_local),
            W::Call(virtual_call(Builtin::Method, "getModifiers", "()I", l)?),
            W::I32Const(crate::java::classfile::STATIC as i32),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::Servlet(ElMethodNotFoundException)),
            W::LocalGet(name_local),
            c,
        );
        c.extend([
            W::End,
            W::Else,
            W::LocalGet(base_local),
            W::Call(virtual_call(
                Builtin::Object,
                "getClass",
                "()Ljava/lang/Class;",
                l,
            )?),
            W::LocalGet(name_local),
            W::LocalGet(param_types_local),
            W::Call(virtual_call(
                Builtin::Class,
                "getMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                l,
            )?),
            W::LocalSet(member_local),
            W::End,
            W::Br(2),
        ]);
        exceptions::close_catch(c);
        c.extend([
            W::LocalTee(member_local),
            W::RefTestNonNull(HeapType::Concrete(
                l.builtin_instance(Builtin::NoSuchMethodException),
            )),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(member_local),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::Servlet(ElMethodNotFoundException)),
            W::LocalGet(name_local),
            c,
        );
        c.push(W::End);
    }
    Ok(())
}

impl Action {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use self::Action::*;
        let node_ty = l.classes.load_builtin(Builtin::Servlet(ElNode));
        let bool_box = static_call(
            class,
            Builtin::Wrapper(Primitive::Boolean),
            "valueOf",
            "(Z)Ljava/lang/Boolean;",
            l,
        )?;
        match self {
            Eval | EvalMessage => {
                // static eval(ElNode node, ELContext ctx) -> Object
                // locals: 2=kind (I32), 3=left (PAYLOAD), 4=right (PAYLOAD), 5=cmp (I32)
                let to_bool = call_eval(
                    class,
                    "toBool",
                    "(Ljava/lang/Object;Ljakarta/el/ELContext;)Z",
                    l,
                )?;
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::I32Const(NODE_LITERAL),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 1, 0, c);
                c.extend([W::Return, W::End]);

                // A validation message can only read its own bindings and properties.
                // Recurse through the same entry point even in operators and subscripts.
                let message = self == EvalMessage;
                let recurse = call_eval(
                    class,
                    if message { "evalMessage" } else { "eval" },
                    EVAL_DESC,
                    l,
                )?;
                let child = |field, c: &mut Vec<W<'static>>| {
                    node_field(node_ty, field, 0, c);
                    c.extend([W::LocalGet(1), W::Call(recurse)]);
                };
                if message {
                    message_format(class, node_ty, recurse, l, c)?;
                    c.extend([
                        W::LocalGet(2),
                        W::I32Const(NODE_IDENT),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    let standard = l.classes.load_builtin(Builtin::Servlet(ElStandardContext));
                    c.extend(get(standard, standard::BEANS, 1));
                    c.push(W::LocalSet(3));
                    node_field(node_ty, 1, 0, c);
                    c.extend([
                        W::LocalSet(4),
                        W::LocalGet(3),
                        W::LocalGet(4),
                        W::Call(virtual_call(
                            MAP,
                            "containsKey",
                            "(Ljava/lang/Object;)Z",
                            l,
                        )?),
                        W::If(BlockType::Empty),
                        W::LocalGet(3),
                        W::LocalGet(4),
                        W::Call(virtual_call(
                            MAP,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                            l,
                        )?),
                        W::Return,
                        W::End,
                    ]);
                    throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                    c.push(W::End);
                    c.extend([
                        W::LocalGet(2),
                        W::I32Const(NODE_PROPERTY),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    child(1, c);
                    c.extend([W::LocalTee(3), W::RefIsNull, W::If(BlockType::Empty)]);
                    throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                    c.push(W::End);
                    child(2, c);
                    c.extend([
                        W::LocalSet(4),
                        W::Call(word("class", l)),
                        W::LocalGet(4),
                        W::Call(l.string_equals()),
                        W::If(BlockType::Empty),
                    ]);
                    throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                    c.push(W::End);
                    emit_set_resolved(1, 0, l, c)?;
                    emit_get_resolver(1, l, c)?;
                    c.extend([
                        W::LocalGet(1), W::LocalGet(3), W::LocalGet(4),
                        W::Call(virtual_call(RESOLVER,"getValue",
                            "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",l)?),
                        W::LocalSet(3),
                    ]);
                    emit_is_resolved(1, l, c)?;
                    c.extend([W::If(BlockType::Empty), W::LocalGet(3), W::Return, W::End]);
                    throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                    c.push(W::End);
                } else {
                    for (kind, helper, desc, pass_node) in [
                        (
                            NODE_COMPOSITE,
                            "evalComposite",
                            "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/String;",
                            false,
                        ),
                        (NODE_IDENT, "evalIdent", EVAL_DESC, true),
                        (NODE_PROPERTY, "evalProperty", EVAL_DESC, true),
                        (NODE_METHOD_CALL, "evalMethodCall", EVAL_DESC, true),
                        (NODE_CALL, "evalCall", EVAL_DESC, true),
                        (NODE_FUNC, "evalFunc", EVAL_DESC, true),
                        (
                            NODE_LIST,
                            "evalList",
                            "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;",
                            false,
                        ),
                        (
                            NODE_SET,
                            "evalSet",
                            "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;",
                            false,
                        ),
                    ] {
                        c.extend([
                            W::LocalGet(2),
                            W::I32Const(kind),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                        ]);
                        if pass_node {
                            c.push(W::LocalGet(0));
                        } else {
                            node_field(node_ty, 1, 0, c);
                        }
                        c.extend([
                            W::LocalGet(1),
                            W::Call(call_eval(class, helper, desc, l)?),
                            W::Return,
                            W::End,
                        ]);
                    }

                    // NODE_MAP
                    c.extend([
                        W::LocalGet(2),
                        W::I32Const(NODE_MAP),
                        W::I32Eq,
                        W::If(BlockType::Empty),
                    ]);
                    node_field(node_ty, 1, 0, c);
                    node_field(node_ty, 2, 0, c);
                    c.extend([
                        W::LocalGet(1),
                        W::Call(call_eval(
                            class,
                            "evalMap",
                            "(Ljava/util/ArrayList;Ljava/util/ArrayList;Ljakarta/el/ELContext;)Ljava/lang/Object;",
                            l,
                        )?),
                        W::Return,
                        W::End,
                    ]);
                }
                // NODE_NEG
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_NEG),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([
                    W::Call(call_eval(
                        class,
                        "evalNeg",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);

                // NODE_NOT
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_NOT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(to_bool),
                    W::I32Eqz,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // NODE_EMPTY
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_EMPTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([
                    W::Call(call_eval(class, "evalEmpty", "(Ljava/lang/Object;)Z", l)?),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // Arithmetic: NODE_ADD..=NODE_MOD
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_ADD),
                    W::I32GeS,
                    W::LocalGet(2),
                    W::I32Const(NODE_MOD),
                    W::I32LeS,
                    W::I32And,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.push(W::LocalSet(3));
                child(2, c);
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(call_eval(
                        class,
                        "evalArith",
                        "(ILjava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);

                // NODE_CONCAT (+=)
                let str_ty = l.classes.load_builtin(STR);
                let str_mirror = l.class_mirror(str_ty).1;
                let convert = virtual_call(CONTEXT, "convertToType", CONVERT, l)?;
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_CONCAT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                ]);
                child(1, c);
                c.extend([
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::LocalSet(3),
                    W::LocalGet(1),
                ]);
                child(2, c);
                c.extend([
                    W::Call(str_mirror),
                    W::Call(convert),
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        STR,
                        "concat",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);

                // Equality: NODE_EQ | NODE_NE
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_EQ),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Const(NODE_NE),
                    W::I32Eq,
                    W::I32Or,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.push(W::LocalSet(3));
                child(2, c);
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalEq",
                        "(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/el/ELContext;)Z",
                        l,
                    )?),
                    W::LocalGet(2),
                    W::I32Const(NODE_NE),
                    W::I32Eq,
                    W::I32Xor,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // Relational: NODE_LT..=NODE_GE
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_LT),
                    W::I32GeS,
                    W::LocalGet(2),
                    W::I32Const(NODE_GE),
                    W::I32LeS,
                    W::I32And,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.push(W::LocalSet(3));
                child(2, c);
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::I32Const(NODE_LE),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Const(NODE_GE),
                    W::I32Eq,
                    W::I32Or,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                    W::RefIsNull,
                    W::LocalGet(4),
                    W::RefIsNull,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalCompare",
                        "(Ljava/lang/Object;Ljava/lang/Object;Ljakarta/el/ELContext;)I",
                        l,
                    )?),
                    W::LocalSet(5),
                    W::LocalGet(2),
                    W::I32Const(NODE_LT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::I32Const(0),
                    W::I32LtS,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::I32Const(NODE_GT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::I32Const(0),
                    W::I32GtS,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::I32Const(NODE_LE),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::I32Const(0),
                    W::I32LeS,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                    W::LocalGet(5),
                    W::I32Const(0),
                    W::I32GeS,
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // Short-circuit AND
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_AND),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(to_bool),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);
                child(2, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(to_bool),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // Short-circuit OR
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_OR),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(to_bool),
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);
                child(2, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(to_bool),
                    W::Call(bool_box),
                    W::Return,
                    W::End,
                ]);

                // NODE_TERNARY
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_TERNARY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                child(1, c);
                c.extend([W::LocalGet(1), W::Call(to_bool), W::If(BlockType::Empty)]);
                child(2, c);
                c.extend([W::Return, W::End]);
                child(3, c);
                c.extend([W::Return, W::End]);

                if message {
                    throw(Builtin::Servlet(ElException), l, c);
                    return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
                }

                // NODE_ASSIGN
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_ASSIGN),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(4));
                node_field(node_ty, 1, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(call_eval(
                        class,
                        "setTarget",
                        "(Lunjw/internal/ElNode;Ljakarta/el/ELContext;Ljava/lang/Object;)V",
                        l,
                    )?),
                    W::LocalGet(4),
                    W::Return,
                    W::End,
                ]);

                // NODE_SEMI
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_SEMI),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.push(W::Drop);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.extend([W::Return, W::End]);

                // NODE_LAMBDA
                let obj_ty = l.classes.load_builtin(Builtin::Object);
                let obj_mirror = l.class_mirror(obj_ty).1;
                let val_impl = l.builtin_instance(Builtin::Servlet(ElValueImpl));
                let lambda_ty = l.builtin_instance(LAMBDA);
                c.extend([
                    W::LocalGet(2),
                    W::I32Const(NODE_LAMBDA),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 1, 0, c); // params List
                c.extend([W::Call(word("", l)), W::Call(obj_mirror)]);
                node_field(node_ty, 2, 0, c); // body ElNode
                c.extend([
                    W::I32Const(0),
                    W::StructNew(val_impl),
                    W::LocalGet(1), // ctx
                    W::RefNull(NULL_REF),
                    W::StructNew(lambda_ty),
                    W::Return,
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32]);
            }
            EvalComposite => {
                // static evalComposite(ArrayList parts, ELContext ctx) -> String
                // locals: 2=sb (PAYLOAD), 3=i (I32), 4=n (I32)
                let (sb_ty, sb_init) = collections::constructor(class, SB, "()V", l)?;
                let str_ty = l.classes.load_builtin(STR);
                let str_mirror = l.class_mirror(str_ty).1;
                c.extend([
                    W::StructNewDefault(sb_ty),
                    W::LocalTee(2),
                    W::Call(sb_init),
                    W::LocalGet(0),
                    W::Call(virtual_call(LIST, "size", "()I", l)?),
                    W::LocalSet(4),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::I32GeS,
                    W::BrIf(1),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::LocalGet(3),
                    W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::Call(str_mirror),
                    W::Call(virtual_call(CONTEXT, "convertToType", CONVERT, l)?),
                    W::Call(virtual_call(
                        SB,
                        "append",
                        "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
                        l,
                    )?),
                    W::Drop,
                    W::LocalGet(3),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(3),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(2),
                    W::Call(virtual_call(SB, "toString", "()Ljava/lang/String;", l)?),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, ValType::I32]);
            }
            EvalIdent => {
                // static evalIdent(ElNode node, ELContext ctx) -> Object
                // locals: 2=name (PAYLOAD), 3=tmp (PAYLOAD), 4=cls (PAYLOAD)
                node_field(node_ty, 1, 0, c);
                c.extend([
                    W::LocalSet(2),
                    // 1. Lambda argument
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        CONTEXT,
                        "isLambdaArgument",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        CONTEXT,
                        "getLambdaArgument",
                        "(Ljava/lang/String;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                // 2. Captured VariableMapper ValueExpression
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        VALUE_EXPR,
                        "getValue",
                        "(Ljakarta/el/ELContext;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                // 3. ELResolver
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(3),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::Return,
                    W::End,
                    // 4. ImportHandler
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        CONTEXT,
                        "getImportHandler",
                        "()Ljakarta/el/ImportHandler;",
                        l,
                    )?),
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Builtin::Servlet(ElImportHandler),
                        "resolveClass",
                        "(Ljava/lang/String;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(4),
                    W::StructNew(l.builtin_instance(EL_CLASS)),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Builtin::Servlet(ElImportHandler),
                        "resolveStatic",
                        "(Ljava/lang/String;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Block(BlockType::Empty),
                ]);
                exceptions::open_catch(c);
                c.extend([
                    W::LocalGet(4),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getField",
                        "(Ljava/lang/String;)Ljava/lang/reflect/Field;",
                        l,
                    )?),
                    W::LocalTee(3),
                    W::Call(virtual_call(Builtin::Field, "getModifiers", "()I", l)?),
                    W::I32Const(crate::java::classfile::STATIC as i32),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::RefNull(NULL_REF),
                    W::Call(virtual_call_from(
                        class,
                        Builtin::Field,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::Br(2),
                ]);
                exceptions::close_catch(c);
                c.extend([
                    W::LocalTee(3),
                    W::RefTestNonNull(HeapType::Concrete(
                        l.builtin_instance(Builtin::ReflectiveOperationException),
                    )),
                    W::LocalGet(3),
                    W::RefTestNonNull(HeapType::Concrete(
                        l.builtin_instance(Builtin::SecurityException),
                    )),
                    W::I32Or,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::End,
                    // An imported static method is resolved by evalCall
                    // after the field lookup fails.
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::End,
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElPropertyNotFoundException)),
                    W::LocalGet(2),
                    c,
                );
                return Ok(vec![PAYLOAD; 3]);
            }
            EvalProperty => {
                // static evalProperty(ElNode node, ELContext ctx) -> Object
                // locals: 2=base, 3=prop
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                ]);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(3));
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                ]);
                return Ok(vec![PAYLOAD; 2]);
            }
            EvalMethodCall => {
                // static evalMethodCall(ElNode node, ELContext ctx) -> Object
                // locals: 2=base, 3=prop, 4=args, 5=res
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                ]);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(3));
                node_field(node_ty, 3, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalArgs",
                        "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(4),
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::RefNull(NULL_REF),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "invoke",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::Return,
                    W::End,
                ]);
                // Fallback: property returning a LambdaExpression
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([
                    W::LocalGet(5),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(LAMBDA))),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        LAMBDA,
                        "invoke",
                        "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                return Ok(vec![PAYLOAD; 4]);
            }
            EvalCall => {
                // static evalCall(ElNode node, ELContext ctx) -> Object
                // locals: 2=target, 3=args, 4=val, 5=res
                node_field(node_ty, 1, 0, c);
                c.push(W::LocalSet(2));
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalArgs",
                        "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(3),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::LocalTee(4),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(LAMBDA))),
                    W::If(BlockType::Empty),
                    W::LocalGet(4),
                    W::LocalGet(1),
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        LAMBDA,
                        "invoke",
                        "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::LocalGet(4),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(EL_CLASS))),
                    W::If(BlockType::Empty),
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(word("<init>", l)),
                    W::RefNull(NULL_REF),
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        RESOLVER,
                        "invoke",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::Return,
                    W::End,
                    W::End,
                    // Static method import
                    W::LocalGet(4),
                    W::RefIsNull,
                ]);
                node_field(node_ty, 0, 2, c);
                c.extend([
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        CONTEXT,
                        "getImportHandler",
                        "()Ljakarta/el/ImportHandler;",
                        l,
                    )?),
                    W::LocalTee(5),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                ]);
                node_field(node_ty, 1, 2, c);
                c.extend([
                    W::Call(virtual_call(
                        Builtin::Servlet(ElImportHandler),
                        "resolveStatic",
                        "(Ljava/lang/String;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(5),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::StructNew(l.builtin_instance(EL_CLASS)),
                    W::LocalSet(4),
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([W::LocalGet(1), W::LocalGet(4)]);
                node_field(node_ty, 1, 2, c);
                c.extend([
                    W::RefNull(NULL_REF),
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        RESOLVER,
                        "invoke",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::Return,
                    W::End,
                    W::End,
                    W::End,
                    W::End,
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                return Ok(vec![PAYLOAD; 4]);
            }
            EvalFunc => {
                // static evalFunc(ElNode node, ELContext ctx) -> Object
                c.push(W::LocalGet(1));
                node_field(node_ty, 2, 0, c);
                node_field(node_ty, 3, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalArgs",
                        "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;",
                        l,
                    )?),
                    W::Call(call_eval(
                        class,
                        "invokeStatic",
                        "(Ljakarta/el/ELContext;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                ]);
            }
            InvokeStatic => {
                // static invokeStatic(ELContext ctx, Method m, Object[] argVals) -> Object
                // locals: 3=formals, 4=params, 5=fixed (I32), 6=idx (I32), 7=comp, 8=tail, 9=ex
                let args = l.classes.load("[Ljava/lang/Object;")?;
                let types = l.classes.load("[Ljava/lang/Class;")?;
                let convert = virtual_call(CONTEXT, "convertToType", CONVERT, l)?;
                c.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getParameterTypes",
                        "()[Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(3),
                    cast(types),
                    W::ArrayLen,
                    W::LocalTee(5),
                    W::ArrayNewDefault(args),
                    W::LocalSet(4),
                    // Handle varargs
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Method, "getModifiers", "()I", l)?),
                    W::I32Const(crate::java::classfile::VARARGS as i32),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(5),
                    W::LocalGet(2),
                    cast(args),
                    W::ArrayLen,
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    cast(types),
                    W::LocalGet(5),
                    W::I32Const(1),
                    W::I32Sub,
                    W::ArrayGet(types),
                    W::LocalGet(2),
                    cast(args),
                    W::LocalGet(5),
                    W::I32Const(1),
                    W::I32Sub,
                    W::ArrayGet(args),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "isInstance",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::BrIf(1),
                    W::End,
                    W::LocalGet(5),
                    W::I32Const(1),
                    W::I32Sub,
                    W::LocalTee(5),
                    W::LocalGet(2),
                    cast(args),
                    W::ArrayLen,
                    W::I32GtU,
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElException)),
                    W::Call(word("Wrong number of arguments", l)),
                    c,
                );
                c.extend([
                    W::End,
                    W::LocalGet(4),
                    cast(args),
                    W::LocalGet(5),
                    W::LocalGet(3),
                    cast(types),
                    W::LocalGet(5),
                    W::ArrayGet(types),
                    W::Call(virtual_call(
                        Builtin::Class,
                        "getComponentType",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(7),
                    W::LocalGet(2),
                    cast(args),
                    W::ArrayLen,
                    W::LocalGet(5),
                    W::I32Sub,
                    W::Call(static_call(
                        class,
                        Builtin::ReflectArray,
                        "newInstance",
                        "(Ljava/lang/Class;I)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalTee(8),
                    W::ArraySet(args),
                    W::Else,
                    W::LocalGet(2),
                    cast(args),
                    W::ArrayLen,
                    W::LocalGet(5),
                    W::I32Ne,
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElException)),
                    W::Call(word("Wrong number of arguments", l)),
                    c,
                );
                c.extend([
                    W::End,
                    W::End,
                    // Coerce fixed args
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(6),
                    W::LocalGet(5),
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(4),
                    cast(args),
                    W::LocalGet(6),
                    W::LocalGet(0),
                    W::LocalGet(2),
                    cast(args),
                    W::LocalGet(6),
                    W::ArrayGet(args),
                    W::LocalGet(3),
                    cast(types),
                    W::LocalGet(6),
                    W::ArrayGet(types),
                    W::Call(convert),
                    W::ArraySet(args),
                    W::LocalGet(6),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(6),
                    W::Br(0),
                    W::End,
                    W::End,
                    // Pack varargs tail if allocated
                    W::LocalGet(8),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(6),
                    W::LocalGet(2),
                    cast(args),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(8),
                    W::LocalGet(6),
                    W::LocalGet(5),
                    W::I32Sub,
                    W::LocalGet(0),
                    W::LocalGet(2),
                    cast(args),
                    W::LocalGet(6),
                    W::ArrayGet(args),
                    W::LocalGet(7),
                    W::Call(convert),
                    W::Call(static_call(
                        class,
                        Builtin::ReflectArray,
                        "set",
                        "(Ljava/lang/Object;ILjava/lang/Object;)V",
                        l,
                    )?),
                    W::LocalGet(6),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(6),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::End,
                ]);
                // Invoke public static method
                exceptions::open_catch(c);
                c.extend([
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::LocalGet(4),
                    W::Call(l.invoke_public_static_method(class)?),
                    W::Return,
                ]);
                exceptions::close_catch(c);
                c.extend([
                    W::LocalTee(9),
                    W::RefTestNonNull(HeapType::Concrete(
                        l.builtin_instance(Builtin::ReflectiveOperationException),
                    )),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(9),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::LocalGet(9),
                    W::RefTestNonNull(HeapType::Concrete(
                        l.exception(Builtin::InvocationTargetException),
                    )),
                    W::If(BlockType::Empty),
                    W::LocalGet(9),
                    W::Call(virtual_call(
                        Builtin::InvocationTargetException,
                        "getCause",
                        "()Ljava/lang/Throwable;",
                        l,
                    )?),
                    W::LocalSet(9),
                    W::End,
                ]);
                c.extend(exceptions::new_throwable(
                    l.exception(Builtin::Servlet(ElException)),
                    W::LocalGet(9),
                    W::RefNull(NULL_REF),
                    true,
                ));
                c.push(W::Throw(exceptions::TAG));
                return Ok(vec![
                    PAYLOAD,
                    PAYLOAD,
                    ValType::I32,
                    ValType::I32,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                ]);
            }
            EvalArgs => {
                // static evalArgs(ArrayList list, ELContext ctx) -> Object[]
                // locals: 2=n (I32), 3=arr (PAYLOAD), 4=i (I32)
                let arr_ty = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(LIST, "size", "()I", l)?),
                    W::LocalTee(2),
                    W::ArrayNewDefault(arr_ty),
                    W::LocalSet(3),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(4),
                    W::LocalGet(2),
                    W::I32GeS,
                    W::BrIf(1),
                    W::LocalGet(3),
                    cast(arr_ty),
                    W::LocalGet(4),
                    W::LocalGet(0),
                    W::LocalGet(4),
                    W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::ArraySet(arr_ty),
                    W::LocalGet(4),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(4),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(3),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, ValType::I32]);
            }
            EvalList | EvalSet => {
                // static evalList/evalSet(ArrayList elems, ELContext ctx) -> Object
                // locals: 2=out (PAYLOAD), 3=i (I32), 4=n (I32)
                let kind = if self == EvalList {
                    C::ArrayList
                } else {
                    C::HashSet
                };
                let iface = if self == EvalList {
                    LIST
                } else {
                    Builtin::Collections(C::Set)
                };
                let (ty, init) = collections::constructor(class, Builtin::Collections(kind), "()V", l)?;
                c.extend([
                    W::StructNewDefault(ty),
                    W::LocalTee(2),
                    W::Call(init),
                    W::LocalGet(0),
                    W::Call(virtual_call(LIST, "size", "()I", l)?),
                    W::LocalSet(4),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::I32GeS,
                    W::BrIf(1),
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::LocalGet(3),
                    W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::Call(virtual_call(iface, "add", "(Ljava/lang/Object;)Z", l)?),
                    W::Drop,
                    W::LocalGet(3),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(3),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(2),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, ValType::I32]);
            }
            EvalMap => {
                // static evalMap(ArrayList keys, ArrayList vals, ELContext ctx) -> Object
                // locals: 3=out (PAYLOAD), 4=i (I32), 5=n (I32)
                let (ty, init) = collections::constructor(class, Builtin::Collections(C::HashMap), "()V", l)?;
                let get_at = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?;
                let eval_fn = call_eval(class, "eval", EVAL_DESC, l)?;
                c.extend([
                    W::StructNewDefault(ty),
                    W::LocalTee(3),
                    W::Call(init),
                    W::LocalGet(0),
                    W::Call(virtual_call(LIST, "size", "()I", l)?),
                    W::LocalSet(5),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::I32GeS,
                    W::BrIf(1),
                    W::LocalGet(3),
                    W::LocalGet(0),
                    W::LocalGet(4),
                    W::Call(get_at),
                    W::LocalGet(2),
                    W::Call(eval_fn),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(get_at),
                    W::LocalGet(2),
                    W::Call(eval_fn),
                    W::Call(virtual_call(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Drop,
                    W::LocalGet(4),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(4),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(3),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, ValType::I32]);
            }
            SetTarget => {
                // static setTarget(ElNode node, ELContext ctx, Object val) -> V
                // locals: 3=kind (I32), 4=base (PAYLOAD), 5=prop (PAYLOAD), 6=targetType (PAYLOAD)
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 1, 0, c);
                c.extend([
                    W::LocalSet(5),
                    W::LocalGet(1),
                    W::LocalGet(5),
                    W::Call(virtual_call(
                        CONTEXT,
                        "isLambdaArgument",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotWritableException), l, c);
                c.push(W::End);
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(4),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        VALUE_EXPR,
                        "setValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;)V",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::LocalGet(5),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        RESOLVER,
                        "setValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V",
                        l,
                    )?),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElPropertyNotFoundException)),
                    W::LocalGet(5),
                    c,
                );
                c.extend([
                    W::End,
                    W::Return,
                    W::End,
                    // NODE_PROPERTY
                    W::LocalGet(3),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.push(W::End);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(5));
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getType",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalTee(6),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(6),
                    W::Call(virtual_call(CONTEXT, "convertToType", CONVERT, l)?),
                    W::LocalSet(2),
                    W::End,
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::LocalGet(2),
                    W::Call(virtual_call(
                        RESOLVER,
                        "setValue",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)V",
                        l,
                    )?),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.extend([W::End, W::Return, W::End]);
                throw(Builtin::Servlet(ElPropertyNotWritableException), l, c);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]);
            }
            IsReadOnly => {
                // static isReadOnly(ElNode node, ELContext ctx) -> Z
                // locals: 2=kind (I32), 3=base (PAYLOAD), 4=prop (PAYLOAD), 5=res (I32)
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 1, 0, c);
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        CONTEXT,
                        "isLambdaArgument",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        VALUE_EXPR,
                        "isReadOnly",
                        "(Ljakarta/el/ELContext;)Z",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "isReadOnly",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Servlet(ElPropertyNotFoundException)),
                    W::LocalGet(4),
                    c,
                );
                c.extend([
                    W::End,
                    W::LocalGet(5),
                    W::Return,
                    W::End,
                    // NODE_PROPERTY
                    W::LocalGet(2),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.push(W::End);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(4));
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "isReadOnly",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Z",
                        l,
                    )?),
                    W::LocalSet(5),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::LocalGet(5),
                    W::Return,
                    W::End,
                    W::I32Const(1),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32]);
            }
            GetType => {
                // static getType(ElNode node, ELContext ctx) -> Class
                // locals: 2=kind (I32), 3=base (PAYLOAD), 4=prop (PAYLOAD)
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 1, 0, c);
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        CONTEXT,
                        "isLambdaArgument",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                ]);
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        VALUE_EXPR,
                        "getType",
                        "(Ljakarta/el/ELContext;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::RefNull(NULL_REF),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getType",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    // NODE_PROPERTY
                    W::LocalGet(2),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.push(W::End);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(4));
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                let str_ty = l.classes.load_builtin(STR);
                let str_mirror = l.class_mirror(str_ty).1;
                let bool_ty = l.classes.load_builtin(Builtin::Wrapper(Primitive::Boolean));
                let bool_mirror = l.class_mirror(bool_ty).1;
                let num_ty = l.classes.load_builtin(Builtin::Number);
                let num_mirror = l.class_mirror(num_ty).1;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "getType",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Class;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    // String-typed nodes
                    W::LocalGet(2),
                    W::I32Const(NODE_COMPOSITE),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Const(NODE_CONCAT),
                    W::I32Eq,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::Call(str_mirror),
                    W::Return,
                    W::End,
                    // Boolean-typed nodes
                    W::LocalGet(2),
                    W::I32Const(NODE_NOT),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Const(NODE_EMPTY),
                    W::I32Eq,
                    W::I32Or,
                    W::LocalGet(2),
                    W::I32Const(NODE_EQ),
                    W::I32GeS,
                    W::LocalGet(2),
                    W::I32Const(NODE_OR),
                    W::I32LeS,
                    W::I32And,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::Call(bool_mirror),
                    W::Return,
                    W::End,
                    // Number-typed nodes
                    W::LocalGet(2),
                    W::I32Const(NODE_NEG),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::I32Const(NODE_ADD),
                    W::I32GeS,
                    W::LocalGet(2),
                    W::I32Const(NODE_MOD),
                    W::I32LeS,
                    W::I32And,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::Call(num_mirror),
                    W::Return,
                    W::End,
                    // Fallback: evaluate and getClass
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::LocalGet(3),
                    W::Call(virtual_call(
                        Builtin::Object,
                        "getClass",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD]);
            }
            GetValueRef => {
                // static getValueRef(ElNode node, ELContext ctx) -> ValueReference
                // locals: 2=kind (I32), 3=base (PAYLOAD), 4=prop (PAYLOAD)
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(2),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                ]);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.extend([
                    W::LocalSet(4),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::StructNew(l.builtin_instance(Builtin::Servlet(ElValueReference))),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        VALUE_EXPR,
                        "getValueReference",
                        "(Ljakarta/el/ELContext;)Ljakarta/el/ValueReference;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD]);
            }
            InvokeMethod => {
                // static invokeMethod(ElNode node, ELContext ctx, Class retType, Class[] paramTypes, Object[] params, boolean paramsProvided) -> Object
                // locals: 6=kind (I32), 7=base (PAYLOAD), 8=prop (PAYLOAD), 9=res (PAYLOAD), 10=args (PAYLOAD)
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(6),
                    W::I32Const(NODE_METHOD_CALL),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(7),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.push(W::End);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                c.push(W::LocalSet(8));
                node_field(node_ty, 3, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::Call(call_eval(
                        class,
                        "evalArgs",
                        "(Ljava/util/ArrayList;Ljakarta/el/ELContext;)[Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(10),
                ]);
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(7),
                    W::LocalGet(8),
                    W::RefNull(NULL_REF),
                    W::LocalGet(10),
                    W::Call(virtual_call(
                        RESOLVER,
                        "invoke",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(9),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::Else,
                    W::LocalGet(6),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_eval_child(class, node_ty, 1, 0, 1, l, c)?;
                c.extend([
                    W::LocalTee(7),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElPropertyNotFoundException), l, c);
                c.push(W::End);
                emit_eval_child(class, node_ty, 2, 0, 1, l, c)?;
                // A bare method reference targets the resolved bean itself.
                // Static calls with explicit arguments use NODE_METHOD_CALL.
                c.extend([
                    W::LocalGet(7),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(EL_CLASS))),
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.push(W::End);
                c.push(W::LocalSet(8));
                emit_set_resolved(1, 0, l, c)?;
                emit_get_resolver(1, l, c)?;
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(7),
                    W::LocalGet(8),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        RESOLVER,
                        "invoke",
                        "(Ljakarta/el/ELContext;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Class;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(9),
                ]);
                emit_is_resolved(1, l, c)?;
                c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::Else,
                    W::LocalGet(6),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "evalIdent", EVAL_DESC, l)?),
                    W::LocalTee(7),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(METHOD_EXPR))),
                    W::If(BlockType::Empty),
                    W::LocalGet(7),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        METHOD_EXPR,
                        "invoke",
                        "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(9),
                    W::Else,
                    W::LocalGet(7),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(LAMBDA))),
                    W::If(BlockType::Empty),
                    W::LocalGet(7),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::Call(virtual_call(
                        LAMBDA,
                        "invoke",
                        "(Ljakarta/el/ELContext;[Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::LocalSet(9),
                    W::Else,
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::End,
                    W::Else,
                    W::LocalGet(6),
                    W::I32Const(NODE_CALL),
                    W::I32Eq,
                    W::LocalGet(6),
                    W::I32Const(NODE_FUNC),
                    W::I32Eq,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "eval", EVAL_DESC, l)?),
                    W::LocalSet(9),
                    W::Else,
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::End,
                    W::End,
                    W::End,
                    W::LocalGet(9),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            }
            GetMethodInfo => {
                // static getMethodInfo(ElNode node, ELContext ctx, Class retType, Class[] paramTypes, boolean paramsProvided) -> MethodInfo
                // locals: 5=kind (I32), 6=base, 7=name, 8=member, 9=args
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(5),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_resolve_member(class, node_ty, 6, 7, 8, 9, 3, 1, false, l, c)?;
                c.extend([
                    W::Else,
                    W::LocalGet(5),
                    W::I32Const(NODE_METHOD_CALL),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_resolve_member(class, node_ty, 6, 7, 8, 9, 3, 1, true, l, c)?;
                c.extend([
                    W::Else,
                    W::LocalGet(5),
                    W::I32Const(NODE_FUNC),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                node_field(node_ty, 2, 0, c);
                c.extend([
                    W::LocalSet(8),
                    W::Else,
                    W::LocalGet(5),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "evalIdent", EVAL_DESC, l)?),
                    W::LocalTee(6),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(METHOD_EXPR))),
                    W::If(BlockType::Empty),
                    W::LocalGet(6),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        METHOD_EXPR,
                        "getMethodInfo",
                        "(Ljakarta/el/ELContext;)Ljakarta/el/MethodInfo;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                ]);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.push(W::Else);
                throw(Builtin::Servlet(ElMethodNotFoundException), l, c);
                c.extend([
                    W::End,
                    W::End,
                    W::End,
                    W::End,
                    W::LocalGet(8),
                    W::Call(virtual_call(Builtin::Method, "getName", "()Ljava/lang/String;", l)?),
                    W::LocalGet(8),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getReturnType",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalGet(8),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getParameterTypes",
                        "()[Ljava/lang/Class;",
                        l,
                    )?),
                    W::StructNew(l.builtin_instance(Builtin::Servlet(ElMethodInfo))),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            }
            GetMethodRef => {
                // static getMethodRef(ElNode node, ELContext ctx, Class retType, Class[] paramTypes, boolean paramsProvided) -> MethodReference
                // locals: 5=kind (I32), 6=base, 7=name, 8=member, 9=args, 10=info
                node_field(node_ty, 0, 0, c);
                c.extend([
                    W::LocalTee(5),
                    W::I32Const(NODE_PROPERTY),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                // getMethodReference resolves the arguments present in the
                // expression itself. A property has no evaluated arguments,
                // even if invoke() accepts externally supplied parameters.
                c.extend([
                    W::I32Const(0),
                    W::ArrayNewDefault(l.classes.load("[Ljava/lang/Class;")?),
                    W::LocalSet(3),
                ]);
                emit_resolve_member(class, node_ty, 6, 7, 8, 9, 3, 1, false, l, c)?;
                c.extend([
                    W::Else,
                    W::LocalGet(5),
                    W::I32Const(NODE_METHOD_CALL),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                ]);
                emit_resolve_member(class, node_ty, 6, 7, 8, 9, 3, 1, true, l, c)?;
                c.extend([
                    W::Else,
                    W::LocalGet(5),
                    W::I32Const(NODE_IDENT),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(call_eval(class, "evalIdent", EVAL_DESC, l)?),
                    W::LocalTee(6),
                    W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(METHOD_EXPR))),
                    W::If(BlockType::Empty),
                    W::LocalGet(6),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        METHOD_EXPR,
                        "getMethodReference",
                        "(Ljakarta/el/ELContext;)Ljakarta/el/MethodReference;",
                        l,
                    )?),
                    W::Return,
                    W::End,
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::Else,
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::End,
                    W::End,
                    W::LocalGet(8),
                    W::Call(virtual_call(Builtin::Method, "getName", "()Ljava/lang/String;", l)?),
                    W::LocalGet(8),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getReturnType",
                        "()Ljava/lang/Class;",
                        l,
                    )?),
                    W::LocalGet(8),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getParameterTypes",
                        "()[Ljava/lang/Class;",
                        l,
                    )?),
                    W::StructNew(l.builtin_instance(Builtin::Servlet(ElMethodInfo))),
                    W::LocalSet(10),
                    W::LocalGet(6),
                    W::LocalGet(10),
                    W::LocalGet(8),
                    W::Call(virtual_call(
                        Builtin::Method,
                        "getDeclaredAnnotations",
                        "()[Ljava/lang/annotation/Annotation;",
                        l,
                    )?),
                    W::LocalGet(9),
                    W::StructNew(l.builtin_instance(Builtin::Servlet(ElMethodReference))),
                ]);
                return Ok(vec![
                    ValType::I32,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                    PAYLOAD,
                ]);
            }
        }
        Ok(vec![])
    }
}
