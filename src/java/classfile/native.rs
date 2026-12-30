//! Declarations supplied by optional native libraries. The empty constant
//! pool identifies a declaration created here, never one read from an archive.
use super::*;

impl ClassFile {
    pub(crate) fn native_declaration(name: &str) -> Self {
        ClassFile {
            name: name.into(),
            simple_name: name.rsplit('/').next().unwrap().into(),
            version: ClassVersion {
                major: 52,
                minor: 0,
            },
            access: PUBLIC,
            nesting: ClassNesting::TopLevel,
            declared_member_classes: vec![],
            inner_access: None,
            enclosing_method: None,
            module: None,
            signature: None,
            super_class: Some("java/lang/Object".into()),
            interfaces: vec![],
            fields: vec![],
            methods: vec![],
            nest_host: None,
            nest_members: vec![],
            source_file: None,
            runtime_binding: false,
            runtime_binding_digest: None,
            record: None,
            permitted_subclasses: None,
            bootstraps: vec![],
            visible_annotations: None,
            visible_type_annotations: None,
            pool: Pool {
                entries: vec![Constant::Reserved],
                aliases: None,
                remap_servlet: false,
                linked_names: None,
                hidden_this: None,
            },
        }
    }
    pub(crate) fn declare_method(&mut self, access: u16, name: &str, descriptor: &str) {
        self.methods.push(Method {
            access,
            name: name.into(),
            descriptor: descriptor.into(),
            signature: None,
            exceptions: vec![],
            exception_indices: vec![],
            code: None,
            parameters: None,
            parameter_annotations: None,
            annotation_default: None,
            visible_annotations: None,
            visible_type_annotations: None,
        })
    }

    pub(crate) fn declare_field(&mut self, access: u16, name: &str, descriptor: &str) {
        self.fields.push(Field {
            access,
            name: name.into(),
            descriptor: descriptor.into(),
            constant: None,
            signature: None,
            visible_annotations: None,
            visible_type_annotations: None,
        })
    }
}
