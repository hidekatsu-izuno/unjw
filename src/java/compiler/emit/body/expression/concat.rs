//! String conversion and JVM code generation for Java concatenation expressions.

use anyhow::{Context, Result};

use crate::java::{
    JavaVersion,
    compiler::{
        Symbol,
        syntax::expression::{ExprId, ExprKind},
    },
};

use super::super::Pool;
use super::{BodyEmitter, BodySyntax, Code, Value, VerificationType, binary, slots};

pub(super) const STRING: &str = "Ljava/lang/String;";
const OBJECT: &str = "Ljava/lang/Object;";
const BUILDER: &str = "java/lang/StringBuilder";
const BUILDER_TYPE: &str = "Ljava/lang/StringBuilder;";
const CONCAT_SLOTS: u16 = 200;

pub(super) fn is_concatenation(left: &Value, right: &Value) -> bool {
    left.descriptor == STRING || right.descriptor == STRING
}

impl BodyEmitter<'_, '_, '_> {
    pub(super) fn addition(
        &mut self,
        get: &dyn BodySyntax,
        left: ExprId,
        right: ExprId,
    ) -> Result<Value> {
        // Keep the left-associated sequence so only the numeric prefix is
        // evaluated as arithmetic. A right-hand subexpression keeps its grouping.
        let mut additions = vec![(left, right)];
        let mut first = left;
        while let ExprKind::Binary {
            operator: Symbol::Plus,
            left,
            right,
        } = get.expression(first).kind
        {
            additions.push((left, right));
            first = left;
        }

        let mut left = self.expression(get, first)?;
        let mut additions = additions.into_iter().rev();
        while let Some((left_id, right_id)) = additions.next() {
            let mut right = self.expression(get, right_id)?;
            if is_concatenation(&left, &right) {
                let mut folded = self.constant_text(get, left_id, &left);
                self.extend_constant(&mut folded, get, right_id, &right);
                let mut values = vec![left, right];
                for (_, id) in additions {
                    let value = self.expression(get, id)?;
                    self.extend_constant(&mut folded, get, id, &value);
                    values.push(value);
                }
                return if let Some(text) = folded {
                    self.string_literal(&text)
                } else {
                    emit(self.pool, self.class.release, values, Vec::new())
                };
            }
            self.unbox_operand(&mut left)?;
            self.unbox_operand(&mut right)?;
            left = binary(Symbol::Plus, left, right, Vec::new())?;
        }
        Ok(left)
    }

    fn constant_text(&self, get: &dyn BodySyntax, id: ExprId, value: &Value) -> Option<Vec<u16>> {
        self.constant(get, id)?
            .assigned_to(&value.descriptor)
            .map(|constant| constant.text(self.class.release))
    }

    fn extend_constant(
        &self,
        text: &mut Option<Vec<u16>>,
        get: &dyn BodySyntax,
        id: ExprId,
        value: &Value,
    ) {
        if let Some(prefix) = text {
            if let Some(suffix) = self.constant_text(get, id, value) {
                prefix.extend(suffix);
            } else {
                *text = None;
            }
        }
    }
}

pub(super) fn emit(
    pool: &mut Pool,
    release: JavaVersion,
    values: Vec<Value>,
    prefix: Vec<VerificationType>,
) -> Result<Value> {
    let code = if release >= JavaVersion::Java11 {
        factory(pool, values, prefix)?
    } else {
        builder(pool, values, prefix)?
    };
    Ok(Value {
        descriptor: STRING.into(),
        generic_type: None,
        code,
    })
}

fn argument(descriptor: &str) -> Result<&'static str> {
    Ok(match descriptor {
        STRING => STRING,
        "" => OBJECT,
        "B" | "I" | "S" => "I",
        "C" => "C",
        "D" => "D",
        "F" => "F",
        "J" => "J",
        "Z" => "Z",
        reference if reference.starts_with(['L', '[']) => OBJECT,
        _ => anyhow::bail!("cannot concatenate JVM type {descriptor:?}"),
    })
}

fn builder(pool: &mut Pool, values: Vec<Value>, mut prefix: Vec<VerificationType>) -> Result<Code> {
    let class = pool.class(BUILDER)?;
    let init = pool.member(10, BUILDER, "<init>", "()V")?;
    let mut values = values.into_iter();
    let first = values
        .next()
        .context("missing left concatenation operand")?;
    let first_type = argument(&first.descriptor)?;
    let mut code = first.code;
    code.indexed(0xbb, class, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    code.indexed(0xb7, init, 1, 0)?;
    if slots(first_type) == 2 {
        code.op(&[0x5b], 3, 4)?; // dup_x2
        code.op(&[0x57], 1, 0)?; // pop
    } else {
        code.op(&[0x5f], 2, 2)?; // swap
    }
    append(pool, &mut code, first_type)?;
    prefix.push(VerificationType::Object(class));
    for value in values {
        let descriptor = argument(&value.descriptor)?;
        code.append_with_stack(value.code, &prefix)?;
        append(pool, &mut code, descriptor)?;
    }
    let finish = pool.member(10, BUILDER, "toString", "()Ljava/lang/String;")?;
    code.indexed(0xb6, finish, 1, 1)?;
    Ok(code)
}

fn append(pool: &mut Pool, code: &mut Code, argument: &str) -> Result<()> {
    let append = pool.member(
        10,
        BUILDER,
        "append",
        &format!("({argument}){BUILDER_TYPE}"),
    )?;
    code.indexed(0xb6, append, 1 + slots(argument), 1)
}

fn factory(pool: &mut Pool, values: Vec<Value>, mut stack: Vec<VerificationType>) -> Result<Code> {
    let factory = pool.member(10, "java/lang/invoke/StringConcatFactory", "makeConcat",
        "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;")?;
    let factory = pool.handle(6, factory)?;
    let bootstrap = pool.bootstrap(factory, Vec::new())?;
    let prefix = stack.len();
    let mut arguments = String::new();
    let mut width = 0;

    let mut values = values.into_iter();
    let first = values
        .next()
        .context("missing left concatenation operand")?;
    // The first fragment can also evaluate and save an assignment destination.
    let (first, mut code) = stringify(pool, first)?;
    arguments.push_str(first);
    stack.push(VerificationType::descriptor(pool, first)?);
    width += slots(first);

    for value in values {
        let (descriptor, next) = stringify(pool, value)?;
        let size = slots(descriptor);
        if width + size > CONCAT_SLOTS {
            invoke_factory(pool, &mut code, bootstrap, &arguments, width)?;
            arguments.clear();
            arguments.push_str(STRING);
            stack.truncate(prefix);
            stack.push(VerificationType::descriptor(pool, STRING)?);
            width = 1;
        }
        code.append_with_stack(next, &stack)?;
        arguments.push_str(descriptor);
        stack.push(VerificationType::descriptor(pool, descriptor)?);
        width += size;
    }
    invoke_factory(pool, &mut code, bootstrap, &arguments, width)?;
    Ok(code)
}

fn stringify(pool: &mut Pool, mut value: Value) -> Result<(&'static str, Code)> {
    let descriptor = argument(&value.descriptor)?;
    if descriptor == OBJECT {
        // Invoke user-defined toString before evaluating the next operand.
        let convert = pool.member(
            10,
            "java/lang/String",
            "valueOf",
            "(Ljava/lang/Object;)Ljava/lang/String;",
        )?;
        value.code.indexed(0xb8, convert, 1, 1)?;
        return Ok((STRING, value.code));
    }
    Ok((descriptor, value.code))
}

fn invoke_factory(
    pool: &mut Pool,
    code: &mut Code,
    bootstrap: u16,
    arguments: &str,
    width: u16,
) -> Result<()> {
    let shape = format!("({arguments}){STRING}");
    let site = pool.dynamic_call(bootstrap, "makeConcat", &shape)?;
    let [high, low] = site.to_be_bytes();
    code.op(&[0xba, high, low, 0, 0], width, 1)
}
