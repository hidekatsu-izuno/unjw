//! Type relations on the compiler-owned mirrors.
use super::mirrors::{ARRAY, BOUNDS, GENERIC, MISSING, PRIMITIVE, WILD};
use super::*;
mod capture;
mod comparison;
mod conversion;
mod hierarchy;
mod substitution;
const ET: &str = "javax/lang/model/type/ExecutableType";
const DT: &str = "javax/lang/model/type/DeclaredType";
const TV: &str = "javax/lang/model/type/TypeVariable";
const PT: &str = "javax/lang/model/type/PrimitiveType";
const AT: &str = "javax/lang/model/type/ArrayType";
const TE: &str = "javax/lang/model/element/TypeElement";
const EK: &str = "javax/lang/model/element/ElementKind";
const TP: &str = "javax/lang/model/element/TypeParameterElement";
const PARAM: &str = "UnjwParameter";
const FUNCTION: &str = "UnjwExecutableType";
const SAME: &[&str] = &[ET, TYPE, ET, TYPE];
const LISTS: &[&str] = &[ET, LIST, ET, LIST];
const PAIR: &[&str] = &[TYPE, TYPE];

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    comparison::emit(b)?;
    conversion::emit(b)?;
    hierarchy::emit(b)?;
    capture::emit(b)?;
    substitution::emit(b)
}

fn field(m: &mut Method, index: u16, ty: &str, name: &str, result: &str) -> Result<()> {
    m.load(index)?;
    m.cast(ty)?;
    m.read_from(ty, name, result)
}
fn is(m: &mut Method, index: u16, ty: &str, yes: bool) -> Result<usize> {
    m.load(index)?;
    m.instance(ty)?;
    m.branch(if yes { TRUE } else { FALSE })
}
fn size(m: &mut Method, i: u16) -> Result<()> {
    m.load(i)?;
    m.interface(LIST, "size", &[], "I")
}
fn compare(m: &mut Method, op: u8) -> Result<()> {
    let yes = m.branch(op)?;
    m.bool_result(false)?;
    m.join(&[yes])?;
    m.bool_result(true)
}
fn interface(m: &mut Method, index: u16, ty: &str, method: &str, result: &str) -> Result<()> {
    m.load(index)?;
    m.cast(ty)?;
    m.interface(ty, method, &[], result)
}
fn named(m: &mut Method, index: u16, name: &str) -> Result<()> {
    m.load(index)?;
    m.literal(name)?;
    m.static_call(MODEL, "named", &[TYPE, STR], "Z")
}
fn object(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.literal("java.lang.Object")?;
    m.call(MODEL, "mirror", &[STR], TYPE)
}
