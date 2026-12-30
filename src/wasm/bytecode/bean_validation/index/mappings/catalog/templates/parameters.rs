//! Derive every unknown type in one XML executable from the same declaration.
use super::*;
use crate::wasm::{bytecode::boxing::Primitive, dynamic_class::method_signature};
use std::collections::BTreeMap;

const SLOT: &str = "unjw.__parameter_slot";
const DESC: &str = "Lunjw/__parameter_slot;";
const METHOD: &str = "__unjw_method_slot";

fn type_name(ty: &str) -> Option<String> {
    let name = if ty.starts_with('[') {
        ty.replace('/', ".")
    } else if let Some(class) = ty.strip_prefix('L') {
        class.strip_suffix(';')?.replace('/', ".")
    } else {
        Primitive::of(*ty.as_bytes().first()?)?.name().to_owned()
    };
    Name::Parameter.accepts(&name).then_some(name)
}

fn candidate(expected: &[&str], descriptor: &str) -> Option<Vec<String>> {
    let (params, _) = method_signature(descriptor)?;
    if params.len() != expected.len() {
        return None;
    }
    let mut values = Vec::new();
    for (&want, actual) in expected.iter().zip(params) {
        if want == DESC {
            values.push(type_name(actual)?);
        } else if want != actual {
            return None;
        }
    }
    Some(values)
}

pub(super) fn expand<R: Read + Seek>(xml: &str, out: &mut BTreeSet<String>, l: &mut Linker<R>) {
    if xml.contains(SLOT) || xml.contains(METHOD) {
        return;
    }
    let mut marked = String::with_capacity(xml.len());
    let mut count = 0;
    let mut dynamic_method = false;
    let mut pieces = xml.split('\u{1}');
    marked.push_str(pieces.next().unwrap());
    for tail in pieces {
        match attribute(&marked, tail) {
            Some(Name::Parameter) => {
                count += 1;
                marked.push_str(SLOT);
            }
            Some(Name::Member) if count == 0 && !dynamic_method => {
                dynamic_method = true;
                marked.push_str(METHOD);
            }
            _ => return,
        }
        marked.push_str(tail);
    }
    if count == 0 {
        return;
    }
    let mut beans = BTreeMap::new();
    if parse(&marked, &mut beans, &mut BTreeMap::new()).is_none() {
        return;
    }
    for (owner, bean) in beans {
        for key in bean.methods.keys() {
            let Some((name, params)) = key.split_once('(') else {
                continue;
            };
            // Reject holes spread across unrelated methods or beans.
            if (name == METHOD) != dynamic_method || params.matches(DESC).count() != count {
                continue;
            }
            let signature = format!("({params}V");
            let Some((expected, _)) = method_signature(&signature) else {
                continue;
            };
            let Some(class) = l.classes.bean_file(&owner) else {
                continue;
            };
            for m in &class.methods {
                if m.access & (STATIC | SYNTHETIC) != 0
                    || (dynamic_method && !valid_name(&m.name))
                    || (!dynamic_method && name != m.name)
                {
                    continue;
                }
                let Some(values) = candidate(&expected, &m.descriptor) else {
                    continue;
                };
                if values.len() != count {
                    continue;
                }
                let mut fields = xml.split('\u{1}');
                let mut result = fields.next().unwrap().to_owned();
                for value in dynamic_method
                    .then_some(m.name.as_str())
                    .into_iter()
                    .chain(values.iter().map(String::as_str))
                {
                    result.push_str(value);
                    result.push_str(fields.next().unwrap());
                }
                out.insert(result);
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signatures_preserve_fixed_parameters_and_arity() {
        let expected = ["I", DESC, "J"];
        for (desc, value) in [
            ("(ILjava/lang/String;J)V", Some("java.lang.String")),
            ("(I[[ILjava/lang/String;J)V", None),
            ("(I[[IJ)V", Some("[[I")),
            ("(IZJ)V", Some("boolean")),
            ("(IJ)V", None),
            ("(IZI)V", None),
        ] {
            assert_eq!(
                candidate(&expected, desc),
                value.map(|v| vec![v.to_owned()])
            );
        }
        assert_eq!(
            candidate(&[DESC, "Z", DESC], "([Ljava/lang/String;ZI)V").unwrap(),
            ["[Ljava.lang.String;", "int"]
        );
        assert_eq!(
            candidate(&[DESC, "Z", DESC], "([Ljava/lang/String;JI)V"),
            None
        );
    }
}
