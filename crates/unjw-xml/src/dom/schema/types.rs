use super::*;
use fastxml::schema::types::{DerivationMethod, SimpleType};

const RESTRICTION: i32 = 1;
const EXTENSION: i32 = 2;
const UNION: i32 = 4;
const LIST: i32 = 8;

pub(in super::super) struct Info {
    pub(in super::super) name: NsName,
    ancestors: Vec<(NsName, i32)>,
}

fn builtin_base(name: &str) -> Option<&'static str> {
    Some(match name {
        "anyType" => return None,
        "anySimpleType" => "anyType",
        "normalizedString" => "string",
        "token" => "normalizedString",
        "language" | "Name" | "NMTOKEN" => "token",
        "NCName" => "Name",
        "ID" | "IDREF" | "ENTITY" => "NCName",
        "integer" => "decimal",
        "long" | "nonPositiveInteger" | "nonNegativeInteger" => "integer",
        "negativeInteger" => "nonPositiveInteger",
        "positiveInteger" | "unsignedLong" => "nonNegativeInteger",
        "int" => "long",
        "short" => "int",
        "byte" => "short",
        "unsignedInt" => "unsignedLong",
        "unsignedShort" => "unsignedInt",
        "unsignedByte" => "unsignedShort",
        _ => "anySimpleType",
    })
}

impl Info {
    pub(super) fn new(
        schema: &Schema,
        name: NsName,
        ty: Option<&TypeDef>,
        simple: Option<&SimpleType>,
    ) -> Arc<Self> {
        let mut result = Self {
            name: name.clone(),
            ancestors: Vec::new(),
        };
        let mut current = name;
        let mut definition = ty;
        let mut inline = simple;
        let mut methods = 0;
        let mut seen = std::collections::HashSet::new();
        while seen.insert(current.clone()) {
            let (base, step) = if current.namespace_uri.as_ref() == XSD {
                let item = match current.local_name.as_ref() {
                    "NMTOKENS" => Some("NMTOKEN"),
                    "IDREFS" => Some("IDREF"),
                    "ENTITIES" => Some("ENTITY"),
                    _ => None,
                };
                if let Some(item) = item {
                    result.member(schema, NsName::new(XSD, item), LIST);
                }
                let Some(parent) = builtin_base(&current.local_name) else {
                    break;
                };
                (NsName::new(XSD, parent), RESTRICTION)
            } else if let Some(TypeDef::Complex(c)) = definition {
                (
                    c.base_ns
                        .clone()
                        .unwrap_or_else(|| NsName::new(XSD, "anyType")),
                    if c.derivation == Some(DerivationMethod::Extension) {
                        EXTENSION
                    } else {
                        RESTRICTION
                    },
                )
            } else {
                let Some(s) = inline.take().or_else(|| match definition {
                    Some(TypeDef::Simple(s)) => Some(s),
                    _ => None,
                }) else {
                    break;
                };
                if let Some(item) = &s.item_ns {
                    result.member(schema, item.clone(), LIST);
                }
                for member in s.member_ns.iter().flatten() {
                    result.member(schema, member.clone(), UNION);
                }
                (
                    s.base_ns
                        .clone()
                        .unwrap_or_else(|| NsName::new(XSD, "anySimpleType")),
                    RESTRICTION,
                )
            };
            methods |= step;
            result.ancestors.push((base.clone(), methods));
            current = base;
            definition = schema.type_ns(&current.namespace_uri, &current.local_name);
        }
        Arc::new(result)
    }

    // List and union derivation include restrictions of the item or member
    // type, independently of the restriction ancestry of the container.
    fn member(&mut self, schema: &Schema, mut name: NsName, method: i32) {
        for _ in 0..schema.types_ns.len() + 16 {
            self.ancestors.push((name.clone(), method));
            if name.namespace_uri.as_ref() == XSD {
                let Some(base) = builtin_base(&name.local_name) else {
                    break;
                };
                name = NsName::new(XSD, base);
            } else {
                let Some(TypeDef::Simple(s)) =
                    schema.type_ns(&name.namespace_uri, &name.local_name)
                else {
                    break;
                };
                let Some(base) = &s.base_ns else { break };
                name = base.clone();
            }
        }
    }

    pub(super) fn has_qnames(&self) -> bool {
        self.derived(XSD, Some("QName"), 0)
    }

    pub(super) fn blocked(&self, schema: &Schema, rule: &ElementDef) -> bool {
        let Some(declared) = &rule.type_ns else {
            return false;
        };
        if self.name == *declared {
            return false;
        }
        let mut restriction = rule.block.restriction;
        let mut extension = rule.block.extension;
        if let Some(TypeDef::Complex(base)) =
            schema.type_ns(&declared.namespace_uri, &declared.local_name)
        {
            restriction |= base.block.restriction;
            extension |= base.block.extension;
        }
        self.ancestors.iter().any(|(base, steps)| {
            base == declared
                && (restriction && steps & RESTRICTION != 0 || extension && steps & EXTENSION != 0)
        })
    }

    pub(in super::super) fn derived(&self, ns: &str, name: Option<&str>, mask: i32) -> bool {
        let Some(name) = name.filter(|s| !s.is_empty()) else {
            return false;
        };
        let matches = |n: &NsName| n.namespace_uri.as_ref() == ns && n.local_name.as_ref() == name;
        if matches(&self.name) {
            return mask == 0 || mask & RESTRICTION != 0;
        }
        self.ancestors.iter().any(|(base, steps)| {
            matches(base)
                && (mask == 0
                    || (mask & steps & (UNION | LIST) != 0)
                    || (mask & EXTENSION != 0 && steps & EXTENSION != 0)
                    || (mask & RESTRICTION != 0 && *steps == RESTRICTION))
        })
    }
}
