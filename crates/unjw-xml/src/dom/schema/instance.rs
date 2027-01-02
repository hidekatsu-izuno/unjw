//! XML Schema instance attributes on SAX events.
use super::*;

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

impl Tree {
    pub(super) fn instance_nil(
        &mut self,
        id: Id,
        schema: &Grammar,
        rule: &ElementDef,
        source: Option<&Span>,
        errors: &mut Vec<Diagnostic>,
        phase: Phase,
    ) -> bool {
        let Some(attr) = self.nodes[id]
            .attributes()
            .iter()
            .copied()
            .find(|&a| matches_name(&self.attribute(a).name, "nil", Some(XSI)))
        else {
            return false;
        };
        let raw = String::from_utf16_lossy(&self.attribute_value(attr));
        let value = raw.trim_matches([' ', '\t', '\r', '\n']);
        let nil = rule.nillable && matches!(value, "true" | "1");
        if phase == Phase::Document {
            return nil;
        }
        let element = self.nodes[id].name().unwrap().qualified.clone();
        let mut report = |message: String, closing: bool| {
            errors.push(Diagnostic {
                message: message.into(),
                position: source.map_or((-1, -1), |s| if closing { s.end } else { s.start }),
                ids: source.and_then(|s| s.ids(closing)),
            });
        };
        if phase == Phase::Start {
            self.nodes[attr].schema_type =
                Some(Info::new(schema, NsName::new(XSD, "boolean"), None, None));
            if !rule.nillable {
                report(
                    format!(
                        "cvc-elt.3.1: Attribute '{XSI},nil' must not appear on element '{element}', because the {{nillable}} property of '{element}' is false."
                    ),
                    false,
                );
            }
            if !matches!(value, "true" | "1" | "false" | "0") {
                report(
                    format!(
                        "cvc-datatype-valid.1.2.1: '{value}' is not a valid value for 'boolean'."
                    ),
                    false,
                );
                let q = &self.attribute(attr).name.qualified;
                report(
                    format!(
                        "cvc-attribute.3: The value '{value}' of attribute '{q}' on element '{element}' is not valid with respect to its type, 'boolean'."
                    ),
                    false,
                );
            }
            // The validation serializer needs the canonical boolean. SAX
            // forwards a copy of the caller's original lexical value.
            if nil && value == "1" {
                self.set_attribute_value(attr, Some("true".encode_utf16().collect()));
            }
        } else if nil
            && self.children(id).any(|child| {
                matches!(
                    self.nodes[child].kind,
                    Kind::Element(..) | Kind::Characters(..)
                )
            })
        {
            report(
                format!(
                    "cvc-elt.3.2.1: Element '{element}' cannot have character or element information [children], because '{XSI},nil' is specified."
                ),
                true,
            );
        }
        nil
    }
}
