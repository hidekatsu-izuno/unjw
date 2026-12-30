//! Conditions for inherited executable constraints. Fold fixed attributes
//! here, leaving only factory-selected declarations and values in the Wasm.
use super::*;

#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(in crate::wasm::bytecode::bean_validation) enum Condition {
    Fixed(bool),
    Declaration(DeclarationChoice),
    Present(i32),
    Not(Box<Self>),
    PackedText(i32, i32, bool, bool),
    Equal(Box<(Operand, Operand)>),
    Group(bool, Vec<Self>),
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(in crate::wasm::bytecode::bean_validation) struct Operand(Option<i32>, DefaultValue);

#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum DefaultValue {
    Integer(i32),
    Text(String),
    Inclusive(bool),
    Array(xml_array::Array),
    Annotation(xml_annotation::Literal),
    Flags(Vec<String>),
}

impl Condition {
    pub(in crate::wasm::bytecode::bean_validation) fn negate(self) -> Self {
        match self {
            Self::Fixed(v) => Self::Fixed(!v),
            Self::Not(inner) => *inner,
            _ => Self::Not(Box::new(self)),
        }
    }

    fn group(all: bool, terms: impl IntoIterator<Item = Self>) -> Self {
        let mut tests = Vec::new();
        for term in terms {
            if let Self::Fixed(value) = term {
                if value != all {
                    return Self::Fixed(value);
                }
            } else {
                tests.push(term);
            }
        }
        tests.sort_unstable();
        tests.dedup();
        match tests.len() {
            0 => Self::Fixed(all),
            1 => tests.pop().unwrap(),
            _ => Self::Group(all, tests),
        }
    }

    pub(in crate::wasm::bytecode::bean_validation) fn all(
        terms: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::group(true, terms)
    }

    pub(in crate::wasm::bytecode::bean_validation) fn any(
        terms: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::group(false, terms)
    }

    fn present(rule: &index::Rule) -> Self {
        rule.flag_offset.map_or(Self::Fixed(true), Self::Present)
    }

    // Each selected annotation must have an equal selected counterpart.
    // Check both directions so XML order and inactive alternatives do not
    // affect the result. Repeated identical constraints form one set entry.
    pub(in crate::wasm::bytecode::bean_validation) fn same_rules(
        left: &[index::Rule],
        right: &[index::Rule],
    ) -> Self {
        if let ([a], [b]) = (left, right) {
            return Self::pair(a, b);
        }
        // When each annotation type occurs just once the two directions
        // have the same counterpart. Emit one comparison for each pair.
        if left.len() == right.len() && left.len() > 1 {
            let mut other = BTreeMap::new();
            if right
                .iter()
                .all(|r| other.insert(&r.descriptor, r).is_none())
            {
                let pairs: Option<Vec<_>> = left
                    .iter()
                    .map(|r| Some((r, other.remove(&r.descriptor)?)))
                    .collect();
                if let Some(pairs) = pairs {
                    return Self::all(pairs.into_iter().map(|(a, b)| Self::pair(a, b)));
                }
            }
        }
        let subset = |a: &[index::Rule], b: &[index::Rule]| {
            Self::all(a.iter().map(|r| {
                Self::any(
                    std::iter::once(Self::present(r).negate()).chain(
                        b.iter()
                            .map(|s| Self::all([Self::present(s), Self::same_annotation(r, s)])),
                    ),
                )
            }))
        };
        Self::all([subset(left, right), subset(right, left)])
    }

    fn pair(a: &index::Rule, b: &index::Rule) -> Self {
        Self::any([
            Self::all([Self::present(a).negate(), Self::present(b).negate()]),
            Self::all([
                Self::present(a),
                Self::present(b),
                Self::same_annotation(a, b),
            ]),
        ])
    }

    fn same_annotation(a: &index::Rule, b: &index::Rule) -> Self {
        if a.descriptor != b.descriptor {
            return Self::Fixed(false);
        }
        let fixed = a.bound_offset.is_none() && b.bound_offset.is_none();
        if fixed && a.annotation == b.annotation {
            return Self::Fixed(true);
        }
        if !fixed && !a.descriptor.starts_with(index::PREFIX) {
            if a.elements.len() != b.elements.len() {
                return Self::Fixed(false);
            }
            let mut comparisons = Vec::new();
            for (key, x) in &a.elements {
                let Some(y) = b.elements.get(key) else {
                    return Self::Fixed(false);
                };
                let left = a.custom_offsets.as_ref().and_then(|fields| fields.get(key));
                let right = b.custom_offsets.as_ref().and_then(|fields| fields.get(key));
                if left.is_none() && right.is_none() {
                    if x != y {
                        return Self::Fixed(false);
                    }
                    continue;
                }
                let mut compare = |delta, x, y| {
                    let x = Operand(left.map(|field| field.offset + delta), x);
                    let y = Operand(right.map(|field| field.offset + delta), y);
                    if x != y {
                        comparisons.push(Self::Equal(Box::new((x, y))));
                    }
                };
                use DefaultValue::{Integer, Text};
                match (x, y) {
                    (A::Narrow(_, x), A::Narrow(_, y)) | (A::Integer(x), A::Integer(y)) => {
                        compare(0, Integer(*x), Integer(*y))
                    }
                    (A::Boolean(x), A::Boolean(y)) => {
                        compare(0, Integer(i32::from(*x)), Integer(i32::from(*y)))
                    }
                    (A::Annotation(x), A::Annotation(y)) => compare(
                        0,
                        DefaultValue::Annotation(xml_annotation::Literal::new(x)),
                        DefaultValue::Annotation(xml_annotation::Literal::new(y)),
                    ),
                    (A::Array(x), A::Array(y)) => {
                        let Some(desc) = left.or(right).and_then(|field| field.array.as_deref())
                        else {
                            return Self::Fixed(false);
                        };
                        let (Some(x), Some(y)) = (
                            xml_array::Array::new(desc, x),
                            xml_array::Array::new(desc, y),
                        ) else {
                            return Self::Fixed(false);
                        };
                        compare(0, DefaultValue::Array(x), DefaultValue::Array(y));
                    }
                    (A::Enum { name: x, .. }, A::Enum { name: y, .. }) => {
                        compare(0, Text(x.clone()), Text(y.clone()))
                    }
                    (A::Class(x), A::Class(y)) => compare(
                        0,
                        Text(xml_array::binary_name(x)),
                        Text(xml_array::binary_name(y)),
                    ),
                    (A::String(x), A::String(y)) => compare(
                        0,
                        Text(String::from_utf16_lossy(x)),
                        Text(String::from_utf16_lossy(y)),
                    ),
                    (A::Float(x), A::Float(y)) => {
                        compare(0, Integer(*x as i32), Integer(*y as i32))
                    }
                    (A::Double(x), A::Double(y)) => {
                        compare(0, Integer(*x as i32), Integer(*y as i32));
                        compare(4, Integer((*x >> 32) as i32), Integer((*y >> 32) as i32));
                    }
                    (A::Long(x), A::Long(y)) => {
                        compare(0, Integer(*x as i32), Integer(*y as i32));
                        compare(4, Integer((*x >> 32) as i32), Integer((*y >> 32) as i32));
                    }
                    _ => return Self::Fixed(false),
                }
            }
            return Self::all(comparisons);
        }
        let message_slot =
            |a: &index::Rule| a.custom_offsets.as_ref()?.get("message").map(|s| s.offset);
        let dynamic_message = message_slot(a).is_some() || message_slot(b).is_some();
        let attributes = Self::builtin_attributes(a, b, fixed, dynamic_message);
        if !dynamic_message {
            return attributes;
        }
        let operand = |rule: &index::Rule| {
            let message = rules::message_template(rule);
            Operand(message_slot(rule), DefaultValue::Text(message))
        };
        Self::all([attributes, Self::Equal(Box::new((operand(a), operand(b))))])
    }

    fn builtin_attributes(
        a: &index::Rule,
        b: &index::Rule,
        fixed: bool,
        dynamic_message: bool,
    ) -> Self {
        let keys: &[&str] = match a.descriptor.strip_prefix(index::PREFIX) {
            Some("Size;") => &["min", "max"],
            Some("Digits;") => &["integer", "fraction"],
            Some("Min;" | "Max;") => &["value"],
            Some("DecimalMin;" | "DecimalMax;") => &["value", "inclusive"],
            Some("Pattern;" | "Email;") => &["regexp", "flags"],
            _ => &[],
        };
        // Omitted annotation elements are equal to their declared defaults.
        // Compare only explicitly present keys so identical annotations
        // never need to materialize defaults such as message strings.
        let runtime = if fixed { &[][..] } else { keys };
        for key in a.elements.keys().chain(b.elements.keys()) {
            if runtime.contains(&key.as_str()) || dynamic_message && key == "message" {
                continue;
            }
            let left = a.elements.get(key);
            let right = b.elements.get(key);
            if left == right {
                continue;
            }
            let Some(Builtin::Annotation(annotation::Class::Jakarta(kind))) =
                internal(&a.descriptor).and_then(Builtin::by_name)
            else {
                return Self::Fixed(false);
            };
            if left.is_some() && right.is_some()
                || kind.default_value(key).as_ref() != left.or(right)
            {
                return Self::Fixed(false);
            }
        }
        if fixed || keys.is_empty() {
            return Self::Fixed(true);
        }
        let values = |rule: &index::Rule| {
            use DefaultValue::*;
            let pos = rule.limit_offset("value");
            let pair = |x, y| {
                [
                    Operand(pos, Integer(x)),
                    Operand(pos.map(|p| p + 4), Integer(y)),
                ]
            };
            let number = |key: &str, default| match rule.elements.get(key) {
                Some(A::Integer(n)) => *n,
                _ => default,
            };
            let text = |key: &str| match rule.elements.get(key) {
                Some(A::String(units)) => Text(String::from_utf16_lossy(units)),
                _ => Text(".*".to_owned()),
            };
            match keys {
                ["value"] => {
                    let Some(A::Long(n)) = rule.elements.get("value") else {
                        return None;
                    };
                    Some(pair(*n as i32, (*n >> 32) as i32))
                }
                ["value", "inclusive"] => {
                    let inclusive =
                        !matches!(rule.elements.get("inclusive"), Some(A::Boolean(false)));
                    let default = if rule.custom_offsets.is_some() {
                        Integer(i32::from(inclusive))
                    } else {
                        Inclusive(inclusive)
                    };
                    Some([
                        Operand(rule.limit_offset("value"), text("value")),
                        Operand(rule.limit_offset("inclusive"), default),
                    ])
                }
                ["regexp", "flags"] => Some([
                    Operand(rule.limit_offset("regexp"), text("regexp")),
                    Operand(
                        rule.limit_offset("flags"),
                        Flags(rules::flag_names(rule).map(str::to_owned).collect()),
                    ),
                ]),
                [x, y] => Some([
                    Operand(rule.limit_offset(x), Integer(number(x, 0))),
                    Operand(
                        rule.limit_offset(y),
                        Integer(number(y, if *y == "max" { i32::MAX } else { 0 })),
                    ),
                ]),
                _ => None,
            }
        };
        let (Some(left), Some(right)) = (values(a), values(b)) else {
            return Self::Fixed(false);
        };
        if let (Some(x), Some(y)) = (a.bound_offset, b.bound_offset)
            && a.custom_offsets.is_none()
            && b.custom_offsets.is_none()
            && matches!(left[0].1, DefaultValue::Text(_))
        {
            let default = left.iter().zip(&right).all(|(a, b)| a.1 == b.1);
            let regexp = matches!(left[1].1, DefaultValue::Flags(_));
            return Self::PackedText(x.min(y), x.max(y), regexp, default);
        }
        Self::all(left.into_iter().zip(right).map(|(mut x, mut y)| {
            if x == y {
                Self::Fixed(true)
            } else {
                if x > y {
                    std::mem::swap(&mut x, &mut y);
                }
                Self::Equal(Box::new((x, y)))
            }
        }))
    }

    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        match self {
            Self::Fixed(value) => c.push(W::I32Const(i32::from(*value))),
            Self::Declaration((owner, member, choice)) => {
                index::executable_active(owner, *member, *choice, B(Engine), l, c)?
            }
            Self::Present(pos) => index::factory_flag(Some((*pos, true)), B(Engine), l, c)?,
            Self::Not(inner) => {
                inner.emit(l, c)?;
                c.push(W::I32Eqz);
            }
            Self::Group(all, terms) => {
                // Short-circuit before reading unselected XML values. A
                // single result block bounds nesting even for many variants.
                c.push(W::Block(BlockType::Result(ValType::I32)));
                for (i, term) in terms.iter().enumerate() {
                    let last = i + 1 == terms.len();
                    if !last {
                        c.push(W::I32Const(i32::from(!all)));
                    }
                    term.emit(l, c)?;
                    if !last {
                        if *all {
                            c.push(W::I32Eqz);
                        }
                        c.extend([W::BrIf(0), W::Drop]);
                    }
                }
                c.push(W::End);
            }
            Self::PackedText(left, right, regexp, default) => {
                index::descriptor_context(B(Engine), l, c)?;
                c.extend([
                    W::I32Const(*left),
                    W::I32Const(*right),
                    W::I32Const(i32::from(*regexp)),
                    W::I32Const(i32::from(*default)),
                    W::Call(descriptor_call("unjwXmlEqual", XML_EQUAL, l)?),
                ]);
            }
            Self::Equal(pair) => {
                pair.0.emit(l, c)?;
                pair.1.emit(l, c)?;
                c.push(match pair.0.1 {
                    DefaultValue::Integer(_) | DefaultValue::Inclusive(_) => W::I32Eq,
                    DefaultValue::Text(_) => W::Call(l.string_equals()),
                    DefaultValue::Annotation(_) => W::Call(virtual_call(
                        Builtin::Object,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    DefaultValue::Array(ref a) => W::Call(static_call(
                        0,
                        Builtin::by_name("java/util/Arrays").unwrap(),
                        "equals",
                        &format!("({0}{0})Z", a.argument()),
                        l,
                    )?),
                    DefaultValue::Flags(_) => W::Call(static_call(
                        0,
                        Builtin::by_name("java/util/Arrays").unwrap(),
                        "equals",
                        "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
                        l,
                    )?),
                });
            }
        }
        Ok(())
    }
}

impl Operand {
    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let context = |l: &mut Linker<R>, c: &mut Code| {
            if self.0.is_some() {
                index::descriptor_context(B(Engine), l, c)
            } else {
                c.push(W::RefNull(NULL_REF));
                Ok(())
            }
        };
        let offset = self.0.unwrap_or_default();
        match &self.1 {
            DefaultValue::Integer(n) if self.0.is_none() => c.push(W::I32Const(*n)),
            DefaultValue::Integer(n) => {
                context(l, c)?;
                index::integer_value(offset, *n, l, c)?;
            }
            DefaultValue::Inclusive(v) => {
                context(l, c)?;
                index::inclusive_value(offset, *v, l, c)?;
            }
            DefaultValue::Text(value) => {
                context(l, c)?;
                index::text_value(offset, value, l, c)?;
            }
            DefaultValue::Annotation(a) => a.emit(self.0, context, l, c)?,
            DefaultValue::Array(array) => array.emit(self.0, context, l, c)?,
            DefaultValue::Flags(names) => {
                rules::flag_array(offset, names.iter().map(String::as_str), context, l, c)?
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str, offset: i32, key: &str, text: &str) -> index::Rule {
        index::Rule {
            annotation: RuntimeAnnotation {
                descriptor: format!("{}{name};", index::PREFIX),
                elements: [(key.into(), A::String(text.encode_utf16().collect()))].into(),
            },
            bound_offset: Some(offset),
            custom_offsets: None,
            flag_offset: None,
            implicit: None,
            declared_type: None,
        }
    }

    #[test]
    fn reversed_unique_rules_emit_one_packed_check_per_type() {
        let a = rule("Pattern", 8, "regexp", "猫");
        let b = rule("DecimalMin", 16, "value", "2");
        let c = rule("DecimalMin", 24, "value", "2.0");
        let d = rule("Pattern", 32, "regexp", "猫");
        let condition = Condition::same_rules(&[a, b], &[c, d]);
        assert!(
            condition
                == Condition::Group(
                    true,
                    vec![
                        Condition::PackedText(8, 32, true, true),
                        Condition::PackedText(16, 24, false, false),
                    ]
                )
        );
    }

    #[test]
    fn omitted_selectable_constraint_does_not_require_a_match() {
        let mut a = rule("Pattern", 8, "regexp", "猫");
        a.flag_offset = Some(2);
        let mut b = rule("Email", 16, "regexp", "猫");
        b.flag_offset = Some(3);
        let condition = Condition::same_rules(&[a], &[b]);
        assert!(
            condition
                == Condition::all([
                    Condition::Present(2).negate(),
                    Condition::Present(3).negate(),
                ])
        );
    }
}
