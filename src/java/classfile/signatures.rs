//! JVM generic signatures with the type arguments of each enclosing class.

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Type {
    Primitive(char),
    Array(Box<Self>),
    Variable(String),
    Class {
        name: String,
        arguments: Vec<Argument>,
        owner: Option<Box<Type>>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Argument {
    Exact(Type),
    Extends(Type),
    Super(Type),
    Any,
}

pub(crate) struct ClassSignature {
    pub parameters: Vec<TypeParameter>,
    pub parents: Vec<Type>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MethodSignature {
    pub parameters: Vec<TypeParameter>,
    pub formals: Vec<Type>,
    pub result: Type,
    pub throws: Vec<Type>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TypeParameter {
    pub name: String,
    pub bounds: Vec<Type>,
}

pub(crate) fn class(signature: &str) -> Option<ClassSignature> {
    let mut input = Parser(signature);
    let parameters = input.parameters(|_| {})?;
    let mut parents = vec![input.ty(0)?];
    while !input.0.is_empty() {
        parents.push(input.ty(0)?);
    }
    Some(ClassSignature {
        parameters,
        parents,
    })
}

pub(crate) fn field(signature: &str) -> Option<Type> {
    let mut input = Parser(signature);
    let ty = input.ty(0)?;
    input.0.is_empty().then_some(ty)
}

pub(crate) fn method(signature: &str) -> Option<MethodSignature> {
    let mut input = Parser(signature);
    let parameters = input.parameters(|_| {})?;
    input.take('(').then_some(())?;
    let mut formals = Vec::new();
    while !input.take(')') {
        formals.push(input.ty(0)?);
    }
    let result = input.ty(0)?;
    let mut throws = Vec::new();
    while input.take('^') {
        let ty = input.ty(0)?;
        if !matches!(ty, Type::Class { .. } | Type::Variable(_)) {
            return None;
        }
        throws.push(ty);
    }
    input.0.is_empty().then_some(())?;
    Some(MethodSignature {
        parameters,
        formals,
        result,
        throws,
    })
}

/// Index of each parameter's first declared bound in a type annotation.
/// The JVM reserves index zero even for an empty class bound (T::LI;).
pub(crate) fn first_bound_indices(signature: &str) -> Option<Vec<u8>> {
    let mut indices = Vec::new();
    Parser(signature).parameters(|class_bound| indices.push(u8::from(!class_bound)))?;
    Some(indices)
}

struct Parser<'a>(&'a str);

impl<'a> Parser<'a> {
    fn take(&mut self, ch: char) -> bool {
        if let Some(rest) = self.0.strip_prefix(ch) {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn name(&mut self) -> Option<&'a str> {
        let end = self.0.find(['<', '>', ':', ';', '.', '['])?;
        let (name, rest) = self.0.split_at(end);
        self.0 = rest;
        (!name.is_empty()).then_some(name)
    }

    fn parameters(&mut self, mut note_bound: impl FnMut(bool)) -> Option<Vec<TypeParameter>> {
        let mut parameters = Vec::new();
        if self.take('<') {
            while !self.take('>') {
                let name = self.name()?.into();
                self.take(':').then_some(())?;
                let mut bounds = Vec::new();
                let has_class_bound = self.0.starts_with(['L', 'T', '[']);
                note_bound(has_class_bound);
                if has_class_bound {
                    bounds.push(self.ty(0)?);
                }
                while self.take(':') {
                    bounds.push(self.ty(0)?);
                }
                parameters.push(TypeParameter { name, bounds });
            }
        }
        Some(parameters)
    }

    fn ty(&mut self, depth: usize) -> Option<Type> {
        if depth >= 256 {
            return None;
        }
        if self.take('[') {
            return Some(Type::Array(Box::new(self.ty(depth + 1)?)));
        }
        if self.take('T') {
            let name = self.name()?.into();
            self.take(';').then_some(())?;
            return Some(Type::Variable(name));
        }
        if self.take('L') {
            let mut name = self.name()?.to_owned();
            let mut ty = Type::Class {
                name: name.clone(),
                arguments: self.arguments(depth)?,
                owner: None,
            };
            let mut nesting = depth;
            while self.take('.') {
                nesting += 1;
                if nesting >= 256 {
                    return None;
                }
                name.push('$');
                name.push_str(self.name()?);
                ty = Type::Class {
                    name: name.clone(),
                    arguments: self.arguments(nesting)?,
                    owner: Some(Box::new(ty)),
                };
            }
            self.take(';').then_some(())?;
            return Some(ty);
        }
        let code = self.0.chars().next()?;
        matches!(code, 'B' | 'C' | 'D' | 'F' | 'I' | 'J' | 'S' | 'Z' | 'V').then_some(())?;
        self.take(code);
        Some(Type::Primitive(code))
    }

    fn arguments(&mut self, depth: usize) -> Option<Vec<Argument>> {
        let mut arguments = Vec::new();
        if self.take('<') {
            while !self.take('>') {
                let argument = if self.take('*') {
                    Argument::Any
                } else if self.take('+') {
                    Argument::Extends(self.ty(depth + 1)?)
                } else if self.take('-') {
                    Argument::Super(self.ty(depth + 1)?)
                } else {
                    Argument::Exact(self.ty(depth + 1)?)
                };
                arguments.push(argument);
            }
        }
        Some(arguments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_type_arguments_of_member_class_owners() {
        let ty = field("Lp/Outer<TT;>.Inner<Ljava/lang/String;>.Deep;").unwrap();
        let raw = |name: &str| Type::Class {
            name: name.into(),
            arguments: vec![],
            owner: None,
        };
        assert_eq!(
            ty,
            Type::Class {
                name: "p/Outer$Inner$Deep".into(),
                arguments: vec![],
                owner: Some(Box::new(Type::Class {
                    name: "p/Outer$Inner".into(),
                    arguments: vec![Argument::Exact(raw("java/lang/String"))],
                    owner: Some(Box::new(Type::Class {
                        name: "p/Outer".into(),
                        arguments: vec![Argument::Exact(Type::Variable("T".into()))],
                        owner: None,
                    })),
                })),
            },
        );
    }
}

// Retain the original nested type spellings and distinguish an absent class
// bound from an interface bound. Reflection's flattened bounds lose that detail.
pub(crate) fn declaration_parts(kind: i32, text: &str) -> Option<[Vec<String>; 4]> {
    fn ty(p: &mut Parser<'_>, starts: &str) -> Option<String> {
        let before = p.0;
        if !starts.contains(before.chars().next()?) {
            return None;
        }
        p.ty(0)?;
        Some(before[..before.len() - p.0.len()].to_owned())
    }
    fn parameter(p: &mut Parser<'_>) -> Option<[Vec<String>; 4]> {
        let name = p.name()?.to_owned();
        p.take(':').then_some(())?;
        let mut bound = vec![];
        if p.0.starts_with(['L', 'T', '[']) {
            bound.push(ty(p, "LT[")?);
        }
        let mut interfaces = vec![];
        while p.take(':') {
            interfaces.push(ty(p, "LT[")?);
        }
        Some([vec![name], bound, interfaces, vec![]])
    }
    let mut p = Parser(text);
    if kind == 2 {
        let result = parameter(&mut p)?;
        return p.0.is_empty().then_some(result);
    }
    let mut params = vec![];
    if p.take('<') {
        while !p.take('>') {
            let before = p.0;
            parameter(&mut p)?;
            params.push(before[..before.len() - p.0.len()].to_owned());
        }
    }
    let mut args = vec![];
    let mut throws = vec![];
    let result = match kind {
        0 => {
            let base = ty(&mut p, "L")?;
            while !p.0.is_empty() {
                args.push(ty(&mut p, "L")?);
            }
            base
        }
        1 => {
            p.take('(').then_some(())?;
            while !p.take(')') {
                args.push(ty(&mut p, "LT[BCDFIJSZ")?);
            }
            let result = ty(&mut p, "LT[BCDFIJSZV")?;
            while p.take('^') {
                throws.push(ty(&mut p, "LT")?);
            }
            result
        }
        _ => return None,
    };
    p.0.is_empty()
        .then_some([params, vec![result], args, throws])
}
