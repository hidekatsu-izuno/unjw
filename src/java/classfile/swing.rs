//! Adapt the optional Swing crate's class definitions to the VM.
use super::*;
use unjw_swing::api::Literal;

pub(crate) fn declaration(name: &str, release: u16) -> Option<ClassFile> {
    let spec = unjw_swing::api::definition_for(name, release)?;
    let mut file = ClassFile::native_declaration(name);
    file.access = spec.access;
    file.super_class = spec.super_class;
    file.signature = spec.signature;
    file.interfaces = spec.interfaces;
    file.visible_annotations = spec.visible_annotations;
    file.pool
        .entries
        .extend(spec.constants.into_iter().map(|v| match v {
            Literal::Integer(n) => Constant::Number(Number::Int(n)),
            Literal::Text(s) => Constant::AsciiText(s.into()),
            Literal::String(i) => Constant::String(i),
        }));
    for field in spec.fields {
        file.declare_field(field.access, &field.name, &field.descriptor);
        file.fields.last_mut()?.constant = field.constant;
    }
    for method in spec.methods {
        file.declare_method(method.access, &method.name, &method.descriptor);
        file.methods.last_mut()?.annotation_default = method.annotation_default;
    }
    Some(file)
}

impl ClassFile {
    // Abstract Swing interfaces have no native method to dispatch, but
    // they still need a distinct class identity as array components.
    pub(crate) fn swing_declaration(&self) -> bool {
        // An application class file also needs an entry for its own class.
        self.name.starts_with("javax/swing/")
            && self.pool.entries.iter().skip(1).all(|entry| {
                matches!(
                    entry,
                    Constant::Number(Number::Int(_)) | Constant::AsciiText(_) | Constant::String(_)
                )
            })
    }

    pub(crate) fn swing_binding(&self) -> bool {
        self.swing_declaration() && unjw_swing::api::binding(&self.name)
    }
}
#[cfg(test)]
mod inventory;
