//! Structural classfile decoding shared by the bytecode linker and verifier.

#[cfg(feature = "swing")]
pub(crate) mod swing;
#[cfg(any(feature = "swing",feature = "remote-rmi"))]
mod native;
#[cfg(feature = "remote-rmi")]
pub(crate) mod remote_rmi;
mod annotations;
mod attribute_size;
mod format;
pub use format::ClassFormatFailure;
pub(crate) mod image;
pub(super) mod module;
pub(crate) mod signatures;

pub(crate) use annotations::AnnotationMetadata;
pub(crate) use annotations::{AnnotationValue, RuntimeAnnotation, declarations_with_members, runtime_annotations};
pub(crate) use annotations::{ClassDeclarations, class_declarations};
pub(crate) use annotations::{ModelTypeAnnotation, TypeAnnotation, TypeAnnotationTarget, TypePathStep};
pub(crate) use module::ModuleDescriptor;
pub(crate) use module::{MANDATED, STATIC_PHASE, TRANSITIVE};

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use anyhow::{Context, Result, bail, ensure};

use super::{JavaVersion, binary_archive::ClassVersion};

pub(crate) const PUBLIC: u16 = 0x0001;
pub(crate) const PRIVATE: u16 = 0x0002;
pub(crate) const STATIC: u16 = 0x0008;
pub(crate) const TRANSIENT: u16 = 0x0080;
pub(crate) const FINAL: u16 = 0x0010;
pub(crate) const VOLATILE: u16 = 0x0040;
pub(crate) const SYNCHRONIZED: u16 = 0x0020;
pub(crate) const BRIDGE: u16 = 0x0040;
pub(crate) const VARARGS: u16 = 0x0080;
pub(crate) const NATIVE: u16 = 0x0100;
pub(crate) const MODULE: u16 = 0x8000;
pub(crate) const INTERFACE: u16 = 0x0200;
pub(crate) const ABSTRACT: u16 = 0x0400;
pub(crate) const PROTECTED: u16 = 0x0004;
pub(crate) const SYNTHETIC: u16 = 0x1000;
pub(crate) const ANNOTATION: u16 = 0x2000;
pub(crate) const ENUM: u16 = 0x4000;
pub(super) const RUNTIME_BINDING: &str = "UnjwRuntimeBinding";

#[derive(Clone, Copy, Default)]
struct AttributeStatus {
    payload_offset: usize,
    duplicate: bool,
    wrong_length: bool,
}

/// Attribute table row retained only for ClassFile.parse. The first u2 is
/// a pool index for Signature, SourceFile and other single-reference views.
pub(crate) struct ModelAttribute {
    pub name: String,
    pub name_index: u16,
    pub first: Option<u16>,
    status: AttributeStatus,
    max_locals: Option<u16>,
}

impl ModelAttribute {
    pub(crate) fn payload_offset(&self) -> usize {
        self.status.payload_offset
    }

    fn new(name: &str, name_index: u16, data: &[u8], status: AttributeStatus) -> Self {
        Self {
            name: name.to_owned(),
            name_index,
            status,
            max_locals: if name == "Code" {
                data.get(2..).and_then(|bytes| bytes.first_chunk().copied().map(u16::from_be_bytes))
            } else {
                None
            },
            first: data.first_chunk().copied().map(u16::from_be_bytes),
        }
    }
}

#[derive(Default)]
pub(crate) struct ModelAttributes {
    // Only java.lang.classfile defers semantic errors until ClassFile.verify.
    singleton_mask: Option<fn(&str) -> u64>,
    // Keep exact references for ClassFile.parse, including duplicate pool entries.
    pub nest_indices: Vec<u16>,
    pub permitted_indices: Vec<u16>,
    pub enclosing_method_index: u16,
    pub this_index: u16,
    pub super_index: u16,
    pub interface_indices: Vec<u16>,
    pub field_indices: Vec<[u16; 2]>,
    pub method_indices: Vec<[u16; 2]>,
    pub component_indices: Vec<[u16; 2]>,
    retain_bytes: Option<fn(&str) -> bool>,
    pub raw: HashMap<(ModelOwner, usize), Vec<u8>>,
    pub class: Vec<ModelAttribute>,
    pub module_data: module::ModuleData,
    pub source_id: Option<Vec<u16>>,
    pub compilation_id: Option<Vec<u16>>,
    pub fields: Vec<Vec<ModelAttribute>>,
    pub components: Vec<Vec<ModelAttribute>>,
    pub methods: Vec<Vec<ModelAttribute>>,
    pub code: Vec<ModelCode>,
    pub inner_classes: Vec<InnerClassInfo>,
    pub annotations: Vec<(ModelOwner, ModelAnnotation, Vec<u16>)>,
}

#[derive(Default)]
pub(crate) struct ModelCode {
    pub catch_types: Vec<u16>,
    pub type_annotations: Vec<(bool, Vec<ModelTypeAnnotation>, Vec<u16>)>,
    pub type_labels: Vec<usize>,
    retain_bytes: Option<fn(&str) -> bool>,
    pub raw: HashMap<usize, Vec<u8>>,
    pub attributes: Vec<ModelAttribute>,
    pub variables: Vec<ModelVariable>,
    // Retain classfile order and the boundaries of repeated debug tables.
    pub raw_lines: Vec<(u16, u16)>,
    pub debug_ranges: Vec<std::ops::Range<usize>>,
    pub character_ranges: Vec<ModelCharacterRange>,
    pub drop_debug: bool,
}

pub(crate) struct ModelCharacterRange {
    pub start: u16,
    pub end: u16,
    pub source_start: i32,
    pub source_end: i32,
    pub flags: u16,
}
pub(crate) struct ModelVariable {
    pub name_index: u16,
    pub descriptor_index: u16,
    pub generic: bool,
    pub slot: u16,
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub descriptor: String,
}

pub(crate) enum ModelAnnotation {
    Types(bool, Vec<TypeAnnotation>),
    Declaration(bool, Vec<RuntimeAnnotation>),
    Parameters(bool, Vec<Vec<RuntimeAnnotation>>),
    Default(AnnotationValue),
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(crate) enum ModelOwner {
    Class,
    Component(usize),
    Field(usize),
    Method(usize),
}

impl ModelAttributes {
    fn record(
        &mut self,
        owner: ModelOwner,
        pool: &Pool,
        attribute: &str,
        name_index: u16,
        bytes: &[u8],
        status: AttributeStatus,
    ) -> Result<()> {
        let order = match owner {
            ModelOwner::Class => &mut self.class,
            ModelOwner::Component(i) => &mut self.components[i],
            ModelOwner::Field(i) => &mut self.fields[i],
            ModelOwner::Method(i) => &mut self.methods[i],
        };
        if self.retain_bytes.is_some_and(|keep| keep(attribute)) {
            self.raw.insert((owner, order.len()), bytes.to_vec());
        }
        order.push(ModelAttribute::new(attribute, name_index, bytes, status));
        // Preserve the physical order but keep the first decoded singleton.
        if status.duplicate {
            return Ok(());
        }
        let mut indices = Vec::new();
        let mut record = |index| indices.push(index);
        let annotation = match attribute {
            "RuntimeVisibleTypeAnnotations" | "RuntimeInvisibleTypeAnnotations" => {
                ModelAnnotation::Types(attribute == "RuntimeVisibleTypeAnnotations",
                    annotations::read_type_attribute_indexed(pool, bytes, &mut record)?)
            }
            "RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations" => {
                ModelAnnotation::Declaration(
                    attribute == "RuntimeVisibleAnnotations",
                    annotations::read_attribute_indexed(pool, bytes, |_| true, &mut record)?,
                )
            }
            "RuntimeVisibleParameterAnnotations" | "RuntimeInvisibleParameterAnnotations" => {
                ModelAnnotation::Parameters(
                    attribute == "RuntimeVisibleParameterAnnotations",
                    annotations::read_parameters_indexed(pool, bytes, &mut record)?,
                )
            }
            "AnnotationDefault" => {
                ModelAnnotation::Default(annotations::read_default_indexed(pool, bytes, &mut record)?)
            }
            _ => return Ok(()),
        };
        self.annotations.push((owner, annotation, indices));
        Ok(())
    }
}

pub(crate) struct InnerClassInfo {
    pub inner_index: u16,
    pub outer_index: u16,
    pub simple_index: u16,
    pub inner: String,
    pub outer: Option<String>,
    pub simple: Option<String>,
    pub access: u16,
}

pub(crate) struct ClassFile {
    pub version: ClassVersion,
    pub access: u16,
    pub name: String,
    pub simple_name: String,
    pub nesting: ClassNesting,
    pub declared_member_classes: Vec<(u16, String)>,
    inner_access: Option<u16>,
    pub enclosing_method: Option<EnclosingMethod>,
    pub module: Option<ModuleDescriptor>,
    pub signature: Option<String>,
    pub super_class: Option<String>,
    pub interfaces: Vec<String>,
    pub fields: Vec<Field>,
    pub methods: Vec<Method>,
    pub nest_host: Option<String>,
    pub nest_members: Vec<String>,
    pub source_file: Option<String>,
    pub runtime_binding: bool,
    pub runtime_binding_digest: Option<[u8; 32]>,
    pub record: Option<Vec<RecordComponent>>,
    pub permitted_subclasses: Option<Vec<String>>,
    bootstraps: Vec<BootstrapMethod>,
    visible_annotations: Option<Vec<u8>>,
    pub visible_type_annotations: Option<Vec<u8>>,
    pool: Pool,
}

pub(crate) enum ClassNesting {
    TopLevel,
    Member { owner: String, access: u16 },
    LocalOrAnonymous,
}

impl ClassFile {
    pub(crate) fn reflected_class_modifiers(&self) -> u16 {
        const JAVA_CLASS_FLAGS: u16 = PUBLIC
            | PRIVATE
            | PROTECTED
            | STATIC
            | FINAL
            | INTERFACE
            | ABSTRACT
            | SYNTHETIC
            | ANNOTATION
            | ENUM;
        self.inner_access.unwrap_or(self.access) & JAVA_CLASS_FLAGS
    }

    pub(crate) fn enclosing_class_name(&self) -> Option<&str> {
        if let Some(info) = &self.enclosing_method {
            return Some(&info.class);
        }
        match &self.nesting {
            ClassNesting::Member { owner, .. } => Some(owner),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct EnclosingMethod {
    pub class: String,
    pub method: Option<(String, String)>,
}

struct BootstrapMethod {
    handle: u16,
    arguments: Vec<u16>,
}

pub(crate) struct DynamicCall<'a> {
    pub name: String,
    pub descriptor: String,
    pub bootstrap: MethodRef,
    pub bootstrap_class_index: u16,
    pub handle_kind: u8,
    pub interface: bool,
    pub arguments: &'a [u16],
}

pub(crate) struct MethodHandle {
    pub kind: u8,
    pub target: MethodRef,
    pub interface: bool,
}

pub(crate) struct Field {
    pub access: u16,
    pub name: String,
    pub descriptor: String,
    pub constant: Option<u16>,
    pub signature: Option<String>,
    visible_annotations: Option<Vec<u8>>,
    pub visible_type_annotations: Option<Vec<u8>>,
}

#[derive(Eq, PartialEq)]
pub(crate) struct RecordComponent {
    pub name: String,
    pub descriptor: String,
    pub signature: Option<String>,
    visible_annotations: Option<Vec<u8>>,
    pub visible_type_annotations: Option<Vec<u8>>,
}

pub(crate) struct Method {
    pub access: u16,
    pub name: String,
    pub descriptor: String,
    pub signature: Option<String>,
    pub exceptions: Vec<String>,
    pub exception_indices: Vec<u16>,
    pub code: Option<Code>,
    pub(crate) parameters: Option<Vec<(u16, u16)>>,
    parameter_annotations: Option<Vec<u8>>,
    annotation_default: Option<Vec<u8>>,
    visible_annotations: Option<Vec<u8>>,
    pub visible_type_annotations: Option<Vec<u8>>,
}

pub(crate) struct MethodParameter {
    pub name: Option<Vec<u16>>,
    pub access: u16,
}

pub(crate) struct Code {
    pub max_stack: u16,
    pub max_locals: u16,
    pub bytes: Vec<u8>,
    pub handlers: Vec<ExceptionHandler>,
    pub stack_map: Option<Vec<u8>>,
    pub lines: Vec<(usize, u16)>,
    pub local_names: Vec<(u16, std::ops::Range<usize>, String)>,
}

impl Code {
    /// Decode JVMS 4.7.4 once for both lowering and Class-File API readers.
    /// A category-2 local occupies one verification entry, not two slots.
    pub(crate) fn visit_stack_maps<T, S>(
        &self,
        mut locals: Vec<T>,
        mut read: impl FnMut(&mut Reader<'_>) -> Result<T>,
        stack_item: impl Fn(T) -> Result<S>,
        mut visit: impl FnMut(u8, usize, &[T], Vec<S>) -> Result<()>,
    ) -> Result<()> {
        let Some(bytes) = &self.stack_map else {
            return Ok(());
        };
        let mut input = Reader::new(bytes);
        let mut next_offset = 0;
        for _ in 0..input.u16()? {
            let tag = input.u8()?;
            let (delta, stack) = match tag {
                0..=63 => (usize::from(tag), Vec::new()),
                64..=127 => (
                    usize::from(tag - 64),
                    vec![stack_item(read(&mut input)?)?],
                ),
                247 => (
                    usize::from(input.u16()?),
                    vec![stack_item(read(&mut input)?)?],
                ),
                248..=250 => {
                    let delta = usize::from(input.u16()?);
                    let dropped = usize::from(251 - tag);
                    ensure!(
                        locals.len() >= dropped,
                        "invalid chopped StackMapTable locals"
                    );
                    locals.truncate(locals.len() - dropped);
                    (delta, Vec::new())
                }
                251 => (usize::from(input.u16()?), Vec::new()),
                252..=254 => {
                    let delta = usize::from(input.u16()?);
                    for _ in 0..tag - 251 {
                        locals.push(read(&mut input)?);
                    }
                    (delta, Vec::new())
                }
                255 => {
                    let delta = usize::from(input.u16()?);
                    locals = (0..input.u16()?)
                        .map(|_| read(&mut input))
                        .collect::<Result<_>>()?;
                    (
                        delta,
                        (0..input.u16()?)
                            .map(|_| read(&mut input).and_then(&stack_item))
                            .collect::<Result<_>>()?,
                    )
                }
                _ => bail!("invalid StackMapTable frame tag {tag}"),
            };
            let offset = next_offset + delta;
            ensure!(
                offset < self.bytes.len(),
                "StackMapTable frame outside Code"
            );
            visit(tag, offset, &locals, stack)?;
            next_offset = offset + 1;
        }
        input.finish()?;
        Ok(())
    }
}

pub(crate) struct ExceptionHandler {
    pub start: usize,
    pub end: usize,
    pub target: usize,
    pub class: Option<String>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct MethodRef {
    pub class: String,
    pub name: String,
    pub descriptor: String,
}

pub(crate) type FieldRef = MethodRef;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Number {
    Int(i32),
    Long(i64),
    Float(u32),
    Double(u64),
}

#[derive(Clone)]
pub(crate) enum Literal {
    Number(Number),
    String(Vec<u16>),
    Class(String),
}

impl ClassFile {
    pub(crate) fn record_components(&self) -> Option<&[RecordComponent]> {
        if self.access & FINAL != 0 && self.super_class.as_deref() == Some("java/lang/Record") {
            self.record.as_deref()
        } else {
            None
        }
    }

    pub fn matches_declaration(&self, implementation: &Self) -> bool {
        use std::collections::HashSet;

        let fields: HashSet<_> = implementation
            .fields
            .iter()
            .map(|field| (&field.name, &field.descriptor, field.access))
            .collect();
        let methods: HashSet<_> = implementation
            .methods
            .iter()
            .map(|method| (&method.name, &method.descriptor, method.access))
            .collect();
        self.name == implementation.name
            && self.access == implementation.access
            && self.super_class == implementation.super_class
            && self.record == implementation.record
            && self.permitted_subclasses == implementation.permitted_subclasses
            && self.interfaces == implementation.interfaces
            && self.fields.len() == implementation.fields.len()
            && self.methods.len() == implementation.methods.len()
            && self
                .fields
                .iter()
                .all(|field| fields.contains(&(&field.name, &field.descriptor, field.access)))
            && self
                .methods
                .iter()
                .all(|method| methods.contains(&(&method.name, &method.descriptor, method.access)))
    }

    pub fn read(bytes: &[u8], target: JavaVersion, preview: bool) -> Result<Self> {
        Self::read_with_servlet_namespace(bytes, target, preview, false)
    }

    pub fn read_with_servlet_namespace(
        bytes: &[u8],
        target: JavaVersion,
        preview: bool,
        remap_servlet: bool,
    ) -> Result<Self> {
        Self::read_linked(bytes, target, preview, remap_servlet, None, None, None)
    }

    pub(crate) fn read_linked(
        bytes: &[u8],
        target: JavaVersion,
        preview: bool,
        remap_servlet: bool,
        aliases: Option<JakartaAliases>,
        names: Option<Arc<HashMap<String, String>>>,
        hidden_name: Option<&str>,
    ) -> Result<Self> {
        let (file, consumed) = Self::read_structure(
            bytes,
            Some((target, preview)),
            remap_servlet,
            aliases,
            names,
            hidden_name,
            None,
        )?;
        ensure!(
            consumed == bytes.len(),
            ClassFormatFailure::Trailing(consumed, file.name.clone())
        );
        Ok(file)
    }

    pub(super) fn read_prefix(
        bytes: &[u8],
        target: JavaVersion,
        preview: bool,
        remap_servlet: bool,
    ) -> Result<(Self, usize)> {
        Self::read_structure(
            bytes,
            Some((target, preview)),
            remap_servlet,
            None,
            None,
            None,
            None,
        )
    }

    /// Keep CLASS-retention annotations for compiler clients while applying
    /// the same version and trailing-data checks as a normal class path read.
    pub(crate) fn read_for_processing(
        bytes: &[u8],
        target: JavaVersion,
        preview: bool,
    ) -> Result<(Self, ModelAttributes)> {
        let mut attributes = ModelAttributes::default();
        let (file, consumed) = Self::read_structure(
            bytes, Some((target, preview)), false, None, None, None, Some(&mut attributes),
        )?;
        ensure!(
            consumed == bytes.len(),
            ClassFormatFailure::Trailing(consumed, file.name.clone())
        );
        Ok((file, attributes))
    }

    pub(crate) fn read_model(bytes: &[u8]) -> Result<(Self, ModelAttributes)> {
        Self::decode_model(bytes, None, None)
    }

    pub(crate) fn read_api_model(
        bytes: &[u8],
        singleton_mask: fn(&str) -> u64,
        retain_bytes: fn(&str) -> bool,
    ) -> Result<(Self, ModelAttributes)> {
        Self::decode_model(bytes, Some(retain_bytes), Some(singleton_mask))
    }

    fn decode_model(
        bytes: &[u8],
        retain_bytes: Option<fn(&str) -> bool>,
        singleton_mask: Option<fn(&str) -> u64>,
    ) -> Result<(Self, ModelAttributes)> {
        let mut attributes = ModelAttributes { retain_bytes, singleton_mask, ..Default::default() };
        let (model, _) =
            Self::read_structure(bytes, None, false, None, None, None, Some(&mut attributes))?;
        Ok((model, attributes))
    }

    fn read_structure(
        bytes: &[u8],
        target: Option<(JavaVersion, bool)>,
        remap_servlet: bool,
        aliases: Option<JakartaAliases>,
        names: Option<Arc<HashMap<String, String>>>,
        hidden_name: Option<&str>,
        mut model: Option<&mut ModelAttributes>,
    ) -> Result<(Self, usize)> {
        let mut input = Reader::new(bytes);
        let singleton_mask = model.as_ref().and_then(|m| m.singleton_mask);
        let defer_checks = singleton_mask.is_some();
        let magic = input.u32()?;
        ensure!(magic == 0xcafebabe, ClassFormatFailure::Magic(magic));
        let version = ClassVersion {
            minor: input.u16()?,
            major: input.u16()?,
        };
        if let Some((target, preview)) = target {
            version.validate(target, preview)?;
        }
        let mut pool = Pool::read_for_version(
            &mut input,
            target.map(|(release, _)| (version.major, release)),
        )?;
        pool.remap_servlet = remap_servlet;
        pool.aliases = aliases;
        pool.linked_names = names;
        let access = input.u16()?;
        let (access, max_bootstrap) = if let Some((release, _)) = target {
            pool.validate_definition(version.major, access, release == JavaVersion::Java8)?
        } else {
            (access, None)
        };
        let is_interface = access & INTERFACE != 0;
        ensure!(
            !is_interface || access & (ABSTRACT | FINAL) == ABSTRACT,
            "an interface must be abstract and cannot be final"
        );
        let this_class = input.u16()?;
        let is_class = |index: u16| {
            matches!(
                pool.entries.get(usize::from(index)),
                Some(Constant::Class(_))
            )
        };
        ensure!(
            is_class(this_class),
            ClassFormatFailure::ThisClass(this_class)
        );
        pool.hidden_this = hidden_name.map(|name| (this_class, name.into()));
        let name = pool.class(this_class)?;
        let parent = input.u16()?;
        if let Some(m) = model.as_mut() {
            m.this_index = this_class;
            m.super_index = parent;
        }
        let invalid = |reason| ClassFormatFailure::InClass(reason, name.clone());
        if target.is_some() && access & MODULE == 0 && name != "java/lang/Object" {
            ensure!(
                is_class(parent),
                invalid(format!("Invalid superclass index {parent}"))
            );
        }
        let super_class = (parent != 0).then(|| pool.class(parent)).transpose()?;
        if target.is_some() && access & MODULE == 0 {
            ensure!(
                !super_class.as_deref().is_some_and(|n| n.starts_with('[')),
                invalid("Bad superclass name".into())
            );
            ensure!(
                !is_interface || super_class.as_deref() == Some("java/lang/Object"),
                invalid("Interfaces must have java.lang.Object as superclass".into())
            );
        }
        let interface_count = input.u16()?;
        let mut seen = std::collections::HashSet::new();
        let interfaces = (0..interface_count)
            .map(|_| {
                let index = input.u16()?;
                if let Some(m) = model.as_mut() {
                    m.interface_indices.push(index);
                }
                ensure!(
                    is_class(index),
                    invalid(format!(
                        "Interface name has bad constant pool index {index}"
                    ))
                );
                if target.is_some() {
                    // Compare class names before relocation, even across distinct pool slots.
                    let Constant::Class(symbol) = pool.entries[index as usize] else {
                        unreachable!()
                    };
                    let raw = pool.text_ref(symbol)?;
                    ensure!(!raw.starts_with('['), invalid("Bad interface name".into()));
                    if interface_count > 1 && !seen.insert(raw.clone()) {
                        bail!(invalid(format!("Duplicate interface name \"{raw}\"")));
                    }
                }
                pool.class(index)
            })
            .collect::<Result<Vec<_>>>()?;
        let checks = format::MemberChecks {
            class: &name,
            interface: is_interface,
            major: version.major,
            java8: matches!(target, Some((JavaVersion::Java8, _))),
        };
        let mut fields = Vec::new();
        let mut field_names = std::collections::HashSet::new();
        for _ in 0..input.u16()? {
            let (access, name, descriptor) = member(
                &pool, &mut input, model.as_mut().map(|m| &mut m.field_indices),
            )?;
            if target.is_some() {
                checks.field(access, &name, &descriptor)?;
            }
            ensure!(
                defer_checks || field_names.insert((name.clone(), descriptor.clone())),
                invalid(format!(
                    "Duplicate field name \"{name}\" with signature \"{descriptor}\""
                ))
            );
            let mut constant = None;
            let mut signature = None;
            let mut annotations = AnnotationAttributes::default();
            if let Some(model) = model.as_mut() {
                model.fields.push(Vec::new());
            }
            attributes_with_input(&pool, &mut input, singleton_mask, |attribute, name_index, bytes, _, status| {
                if let Some(model) = model.as_mut() {
                    model.record(ModelOwner::Field(fields.len()), &pool, attribute, name_index, bytes, status)?;
                    if status.duplicate { return Ok(()); }
                }
                if attribute == "ConstantValue" && (access & STATIC != 0 || model.is_some()) {
                    // The VM ignores instance constants, but javac's classpath model
                    // needs them for constant expressions on final instance fields.
                    ensure!(
                        bytes.len() == 2,
                        invalid(format!(
                            "Invalid ConstantValue field attribute length {}",
                            bytes.len()
                        ))
                    );
                    ensure!(
                        constant.is_none(),
                        invalid("Duplicate ConstantValue attribute".into())
                    );
                    let index = Reader::new(bytes).u16()?;
                    if defer_checks {
                        pool.entry(index)?;
                    } else {
                        checks.constant(&pool, index, &descriptor)?;
                    }
                    constant = Some(index);
                } else if attribute == "Signature" {
                    read_signature(&pool, &mut signature, bytes, &checks, AttributeOwner::Field)?;
                } else {
                    annotations.read(attribute, bytes, &checks, AttributeOwner::Field)?;
                }
                Ok(())
            })?;
            fields.push(Field {
                access,
                name,
                descriptor,
                constant,
                signature,
                visible_annotations: annotations.visible,
                visible_type_annotations: annotations.types,
            });
        }
        let mut methods = Vec::new();
        let mut names = std::collections::HashSet::new();
        for _ in 0..input.u16()? {
            let (mut access, name, descriptor) = member(
                &pool, &mut input, model.as_mut().map(|m| &mut m.method_indices),
            )?;
            // Before classfile 51 the VM supplied ACC_STATIC on class initializers.
            if target.is_some() && version.major < 51 && name == "<clinit>" {
                access |= STATIC;
            }
            let slots = if target.is_some() {
                checks.method(access, &name, &descriptor)?
            } else {
                0
            };
            ensure!(
                defer_checks || names.insert((name.clone(), descriptor.clone())),
                invalid(format!(
                    "Duplicate method name \"{name}\" with signature \"{descriptor}\""
                ))
            );
            let mut code = None;
            let mut signature = None;
            let mut exceptions = None;
            let mut exception_indices = Vec::new();
            let mut parameters = None;
            let mut annotations = AnnotationAttributes::default();
            if let Some(model) = model.as_mut() {
                model.methods.push(Vec::new());
                model.code.push(ModelCode {
                    retain_bytes: model.retain_bytes,
                    ..Default::default()
                });
            }
            attributes_with_input(&pool, &mut input, singleton_mask, |attribute, name_index, bytes, remaining, status| {
                if let Some(model) = model.as_mut() {
                    model.record(ModelOwner::Method(methods.len()), &pool, attribute, name_index, bytes, status)?;
                    if status.duplicate { return Ok(()); }
                }
                if attribute == "Code" {
                    ensure!(
                        defer_checks || access & (NATIVE | ABSTRACT) == 0,
                        invalid("Code attribute in native or abstract methods".into())
                    );
                    ensure!(code.is_none(), invalid("Multiple Code attributes".into()));
                    code = Some(
                        read_code(
                            &pool,
                            remaining,
                            bytes.len(),
                            &checks,
                            singleton_mask,
                            status.payload_offset,
                            model.as_mut().and_then(|m| m.code.last_mut()),
                        )
                        .with_context(|| format!("{name}{descriptor}"))?,
                    );
                } else if attribute == "Signature" {
                    read_signature(
                        &pool,
                        &mut signature,
                        bytes,
                        &checks,
                        AttributeOwner::Method,
                    )?;
                } else if attribute == "Exceptions" {
                    ensure!(
                        exceptions.is_none(),
                        invalid("Multiple Exceptions attributes".into())
                    );
                    // HotSpot checks the declared exception indices before comparing
                    // the consumed byte count with the attribute length. Keep this
                    // cursor separate so a bad length never advances the outer reader.
                    let mut attribute = Reader::new(remaining);
                    let count = attribute.u16()?;
                    let classes = (0..count)
                        .map(|_| {
                            let index = attribute.u16()?;
                            ensure!(
                                is_class(index),
                                invalid(format!(
                                    "Exception name has bad type at constant pool {index}"
                                ))
                            );
                            exception_indices.push(index);
                            pool.class(index)
                        })
                        .collect::<Result<_>>()?;
                    ensure!(
                        attribute.offset() == bytes.len(),
                        invalid("Exceptions attribute has wrong length".into())
                    );
                    exceptions = Some(classes);
                } else if attribute == "MethodParameters" && version.major >= 52 {
                    ensure!(
                        parameters.is_none(),
                        invalid("Multiple MethodParameters attributes".into())
                    );
                    let count = bytes.first().copied().unwrap_or_default();
                    ensure!(
                        bytes.len() == 1 + usize::from(count) * 4,
                        ClassFormatFailure::Member(format!(
                            "Invalid MethodParameters method attribute length {} in class file",
                            bytes.len()
                        ))
                    );
                    let mut attribute = Reader::new(&bytes[1..]);
                    parameters = Some(
                        (0..count)
                            .map(|_| Ok((attribute.u16()?, attribute.u16()?)))
                            .collect::<Result<Vec<_>>>()?,
                    );
                } else {
                    annotations.read(attribute, bytes, &checks, AttributeOwner::Method)?;
                }
                Ok(())
            })?;
            ensure!(
                defer_checks || code.is_some() || access & (NATIVE | ABSTRACT) != 0,
                invalid("Absent Code attribute in method that is not native or abstract".into())
            );
            ensure!(
                code.as_ref()
                    .is_none_or(|body| usize::from(body.max_locals) >= slots),
                invalid("Arguments can't fit into locals".into())
            );
            methods.push(Method {
                access,
                name,
                descriptor,
                signature,
                exceptions: exceptions.unwrap_or_default(),
                exception_indices,
                code,
                // Java 8 synthesizes parameters for an empty table.
                parameters: parameters.filter(|entries| {
                    target.map(|(release, _)| release) != Some(JavaVersion::Java8)
                        || !entries.is_empty()
                }),
                parameter_annotations: annotations.parameters,
                annotation_default: annotations.default_value,
                visible_annotations: annotations.visible,
                visible_type_annotations: annotations.types,
            });
        }
        let mut nest_host = None;
        let mut nest_members = None;
        let mut runtime_binding = false;
        let mut runtime_binding_digest = None;
        let mut record = None;
        let mut permitted_subclasses = None;
        let binary_name = if pool.linked_names.is_some() || pool.hidden_this.is_some() {
            Cow::Owned(pool.unlinked_class(this_class)?)
        } else {
            Cow::Borrowed(name.as_str())
        };
        let mut simple_name = binary_name
            .rsplit('/')
            .next()
            .unwrap_or(&binary_name)
            .to_owned();
        let mut nesting = ClassNesting::TopLevel;
        let mut inner_access = None;
        let mut enclosing_method = None;
        let mut inner_classes = false;
        let mut declared_member_classes = Vec::new();
        let mut bootstraps = None;
        let mut source_file = None;
        let mut annotations = AnnotationAttributes::default();
        let mut module = None;
        let mut signature = None;
        let mut module_packages = None;
        let mut module_main_class = None;
        attributes_with_input(&pool, &mut input, singleton_mask, |attribute, name_index, bytes, _, status| {
            if let Some(model) = model.as_mut() {
                model.record(ModelOwner::Class, &pool, attribute, name_index, bytes, status)?;
                if status.duplicate { return Ok(()); }
            }
            let mut value = Reader::new(bytes);
            let duplicate = || invalid(format!("Multiple {attribute} attributes"));
            let length = || invalid(format!("Wrong {attribute} attribute length"));
            let bad_index =
                |label: &str, index| invalid(format!("{label} {index} has bad constant type"));
            let classes = |value: &mut Reader<'_>, label: &str, mut indices: Option<&mut Vec<u16>>| -> Result<Vec<String>> {
                let count = value.u16()?;
                ensure!(bytes.len() == 2 + usize::from(count) * 2, length());
                (0..count)
                    .map(|_| {
                        let index = value.u16()?;
                        ensure!(is_class(index), bad_index(label, index));
                        if let Some(indices) = indices.as_mut() {
                            indices.push(index);
                        }
                        pool.class(index)
                    })
                    .collect()
            };
            match attribute {
                "Signature" => {
                    return read_signature(
                        &pool,
                        &mut signature,
                        bytes,
                        &checks,
                        AttributeOwner::Class,
                    );
                }
                "Module" if version.major >= 53 => {
                    ensure!(access == MODULE, "Module attribute requires ACC_MODULE");
                    ensure!(module.is_none(), "duplicate Module attribute");
                    module = Some(module::read(&pool, &mut value, model.as_mut().map(|m| &mut m.module_data))?);
                }
                "Record" if version.major >= 60 => {
                    ensure!(record.is_none(), duplicate());
                    record = Some(read_record(&pool, &mut value, &checks, status.payload_offset, model.as_deref_mut())?);
                    ensure!(
                        value.is_empty(),
                        invalid("Record attribute has wrong length".into())
                    );
                }
                "PermittedSubclasses" if version.major >= 61 => {
                    ensure!(
                        defer_checks || access & FINAL == 0,
                        ClassFormatFailure::Member(format!(
                            "PermittedSubclasses attribute in final class file {name}"
                        ))
                    );
                    ensure!(permitted_subclasses.is_none(), duplicate());
                    permitted_subclasses = Some(classes(
                        &mut value,
                        "Permitted subclass class_info_index",
                        model.as_mut().map(|m| &mut m.permitted_indices),
                    )?);
                }
                "InnerClasses" => {
                    ensure!(!inner_classes, duplicate());
                    inner_classes = true;
                    let count = value.u16()?;
                    ensure!(bytes.len() == 2 + 8 * usize::from(count), length());
                    let mut entries = std::collections::HashSet::new();
                    let mut declared = false;
                    for _ in 0..count {
                        let member_index = value.u16()?;
                        ensure!(
                            is_class(member_index),
                            bad_index("inner_class_info_index", member_index)
                        );
                        let member = pool.class(member_index)?;
                        let owner = value.u16()?;
                        let simple = value.u16()?;
                        let access = value.u16()?;
                        ensure!(
                            owner == 0 || is_class(owner),
                            bad_index("outer_class_info_index", owner)
                        );
                        ensure!(
                            simple == 0
                                || matches!(
                                    pool.entries.get(simple as usize),
                                    Some(Constant::AsciiText(_) | Constant::Utf16Text(_))
                                ),
                            bad_index("inner_name_index", simple)
                        );
                        ensure!(
                            defer_checks || member_index != owner,
                            invalid("Class is both outer and inner class".into())
                        );
                        ensure!(
                            entries.insert((member_index, owner, simple, access)),
                            invalid("Duplicate entry in InnerClasses attribute".into())
                        );
                        if let Some(model) = model.as_mut() {
                            model.inner_classes.push(InnerClassInfo {
                                inner_index: member_index,
                                outer_index: owner,
                                simple_index: simple,
                                inner: member.clone(),
                                outer: (owner != 0).then(|| pool.class(owner)).transpose()?,
                                simple: (simple != 0).then(|| pool.text(simple)).transpose()?,
                                access,
                            });
                        }
                        if owner != 0 && pool.class(owner)? == name {
                            declared_member_classes
                                .push((member_index, pool.unlinked_class(member_index)?));
                        }
                        if member == name {
                            ensure!(!declared, "duplicate InnerClasses entry for {name}");
                            declared = true;
                            inner_access = Some(access);
                            simple_name = if simple == 0 {
                                String::new()
                            } else {
                                pool.text(simple)?
                            };
                            nesting = if owner == 0 || simple == 0 {
                                ClassNesting::LocalOrAnonymous
                            } else {
                                ClassNesting::Member {
                                    owner: pool.class(owner)?,
                                    access,
                                }
                            };
                        }
                    }
                }
                "EnclosingMethod" => {
                    ensure!(enclosing_method.is_none(), duplicate());
                    if checks.java8 {
                        ensure!(
                            bytes.len() <= 4,
                            ClassFormatFailure::Trailing(4, name.clone())
                        );
                    } else {
                        ensure!(
                            bytes.len() == 4,
                            invalid(format!(
                                "Wrong EnclosingMethod attribute length {}",
                                bytes.len()
                            ))
                        );
                    }
                    let class_index = value.u16()?;
                    ensure!(
                        is_class(class_index),
                        invalid(
                            "Invalid or out-of-bounds class index in EnclosingMethod attribute"
                                .into()
                        )
                    );
                    let class = pool.class(class_index)?;
                    let index = value.u16()?;
                    let method = if index == 0 {
                        None
                    } else {
                        let Some(&Constant::NameAndType(name, descriptor)) =
                            pool.entries.get(index as usize)
                        else {
                            bail!(invalid("Invalid or out-of-bounds method index in EnclosingMethod attribute".into()));
                        };
                        Some((pool.text(name)?, pool.descriptor(descriptor)?))
                    };
                    if let Some(model) = model.as_mut() {
                        model.enclosing_method_index = index;
                    }
                    enclosing_method = Some(EnclosingMethod { class, method });
                }
                RUNTIME_BINDING => {
                    ensure!(!runtime_binding, "duplicate runtime binding attribute");
                    runtime_binding = true;
                    if !bytes.is_empty() {
                        runtime_binding_digest = Some(value.bytes(32)?.try_into().unwrap());
                    }
                }
                "ModuleResolution" if model.is_some() => {
                    let data = &mut model.as_mut().unwrap().module_data;
                    ensure!(data.resolution.is_none(), duplicate());
                    ensure!(bytes.len() == 2, length());
                    data.resolution = Some(value.u16()?);
                }
                "ModuleHashes" if model.is_some() => {
                    model.as_mut().unwrap().module_data.read_hashes(&pool, &mut value)?;
                }
                "SourceID" | "CompilationID" | "ModuleTarget" if model.is_some() => {
                    let model = model.as_mut().unwrap();
                    let slot = match attribute {
                        "SourceID" => &mut model.source_id,
                        "ModuleTarget" => &mut model.module_data.target,
                        _ => &mut model.compilation_id,
                    };
                    ensure!(slot.is_none(), duplicate());
                    ensure!(bytes.len() == 2, length());
                    let index = value.u16()?;
                    *slot = Some(pool.entry(index)?.text_units()
                        .ok_or_else(|| bad_index(attribute, index))?);
                }
                "SourceFile" => {
                    ensure!(source_file.is_none(), duplicate());
                    ensure!(bytes.len() == 2, length());
                    let index = value.u16()?;
                    source_file = Some(pool.text(index).with_context(|| {
                        invalid(format!(
                            "Invalid SourceFile attribute at constant pool index {index}"
                        ))
                    })?);
                }
                "ModulePackages" if version.major >= 53 && access & MODULE != 0 => {
                    ensure!(
                        module_packages.is_none(),
                        "duplicate ModulePackages attribute"
                    );
                    let mut packages = std::collections::BTreeSet::new();
                    for _ in 0..value.u16()? {
                        let index = value.u16()?;
                        let package = module::package_name(&pool, index)?;
                        if let Some(m) = model.as_mut() {
                            m.module_data.packages.push((index, package.replace('.', "/")));
                        }
                        ensure!(
                            packages.insert(package),
                            "duplicate entry in ModulePackages attribute"
                        );
                    }
                    module_packages = Some(packages);
                }
                "ModuleMainClass" if version.major >= 53 && access & MODULE != 0 => {
                    ensure!(
                        module_main_class.is_none(),
                        "duplicate ModuleMainClass attribute"
                    );
                    module_main_class = Some(pool.class(value.u16()?)?);
                }
                "NestHost" if version.major >= 55 => {
                    ensure!(nest_host.is_none(), duplicate());
                    ensure!(
                        defer_checks || nest_members.is_none(),
                        invalid("Conflicting NestMembers and NestHost attributes".into())
                    );
                    ensure!(bytes.len() == 2, length());
                    let index = value.u16()?;
                    ensure!(
                        is_class(index),
                        bad_index("Nest-host class_info_index", index)
                    );
                    nest_host = Some(pool.class(index)?);
                }
                "NestMembers" if version.major >= 55 => {
                    ensure!(nest_members.is_none(), duplicate());
                    ensure!(
                        defer_checks || nest_host.is_none(),
                        invalid("Conflicting NestHost and NestMembers attributes".into())
                    );
                    nest_members = Some(classes(
                        &mut value,
                        "Nest member class_info_index",
                        model.as_mut().map(|m| &mut m.nest_indices),
                    )?);
                }
                "BootstrapMethods" if version.major >= 51 => {
                    ensure!(bootstraps.is_none(), duplicate());
                    ensure!(
                        bytes.len() >= 2,
                        invalid(format!(
                            "Invalid BootstrapMethods attribute length {}",
                            bytes.len()
                        ))
                    );
                    let count = value.u16()?;
                    ensure!(
                        max_bootstrap.is_none_or(|index| index < count),
                        invalid("Short length on BootstrapMethods".into())
                    );
                    let mut methods =
                        Vec::with_capacity(usize::from(count).min(value.rest.len() / 4));
                    for _ in 0..count {
                        let handle = value.u16()?;
                        if target.is_some() {
                            ensure!(
                                matches!(
                                    pool.entries.get(usize::from(handle)),
                                    Some(Constant::MethodHandle(..))
                                ),
                                invalid(format!(
                                    "bootstrap_method_index {handle} has bad constant type"
                                ))
                            );
                        }
                        let argument_count = value.u16()?;
                        ensure!(
                            usize::from(argument_count) <= value.rest.len() / 2,
                            invalid("Invalid BootstrapMethods num_bootstrap_methods or num_bootstrap_arguments value".into())
                        );
                        let mut arguments = Vec::with_capacity(usize::from(argument_count));
                        for _ in 0..argument_count {
                            let index = value.u16()?;
                            if target.is_some() {
                                ensure!(
                                    pool.entries
                                        .get(usize::from(index))
                                        .is_some_and(Constant::loadable),
                                    invalid(format!(
                                        "argument_index {index} has bad constant type"
                                    ))
                                );
                            }
                            arguments.push(index);
                        }
                        methods.push(BootstrapMethod { handle, arguments });
                    }
                    ensure!(
                        value.is_empty(),
                        invalid("Bad length on BootstrapMethods".into())
                    );
                    bootstraps = Some(methods);
                }
                _ => return annotations.read(attribute, bytes, &checks, AttributeOwner::Class),
            }
            value.finish()
        })?;
        ensure!(
            max_bootstrap.is_none() || bootstraps.is_some(),
            invalid("Missing BootstrapMethods attribute".into())
        );
        if let Some(module) = &mut module {
            if let Some(packages) = module_packages {
                module.packages = packages;
                module.file.packages_declared = true;
            }
            module.file.main_class = module_main_class;
        }
        if access & MODULE != 0 {
            ensure!(
                version.major >= 53
                    && access == MODULE
                    && name == "module-info"
                    && super_class.is_none()
                    && interfaces.is_empty()
                    && fields.is_empty()
                    && methods.is_empty()
                    && module.is_some(),
                "invalid module-info classfile"
            );
        }
        Ok((
            Self {
                version,
                access,
                name,
                simple_name,
                nesting,
                declared_member_classes,
                inner_access,
                enclosing_method,
                module,
                signature,
                super_class,
                interfaces,
                fields,
                methods,
                nest_host,
                nest_members: nest_members.unwrap_or_default(),
                source_file,
                runtime_binding,
                runtime_binding_digest,
                record,
                permitted_subclasses,
                bootstraps: bootstraps.unwrap_or_default(),
                visible_annotations: annotations.visible,
                visible_type_annotations: annotations.types,
                pool,
            },
            input.offset(),
        ))
    }

    pub(crate) fn type_annotations(&self, attribute: Option<&[u8]>) -> Result<Vec<TypeAnnotation>> {
        attribute.map_or_else(
            || Ok(Vec::new()),
            |bytes| annotations::read_type_attribute(&self.pool, bytes),
        )
    }

    pub fn runtime_annotations(
        &self,
        include: impl Fn(&str) -> bool,
    ) -> Result<Vec<RuntimeAnnotation>> {
        self.visible_annotations.as_deref().map_or_else(
            || Ok(Vec::new()),
            |bytes| annotations::read_attribute(&self.pool, bytes, include),
        )
    }

    /// Visit runtime annotation descriptors on members and parameters in
    /// one pass. Constructors are separate because they are never inherited.
    pub(crate) fn visit_member_annotations(
        &self,
        mut visit: impl FnMut(bool, String),
    ) -> Result<()> {
        for field in &self.fields {
            if field.access & SYNTHETIC == 0
                && let Some(bytes) = &field.visible_annotations
            {
                for a in annotations::read_attribute(&self.pool, bytes, |_| true)? {
                    visit(false, a.descriptor);
                }
            }
        }
        for method in &self.methods {
            if method.access & SYNTHETIC != 0 {
                continue;
            }
            let constructor = method.name == "<init>";
            if let Some(bytes) = &method.visible_annotations {
                for a in annotations::read_attribute(&self.pool, bytes, |_| true)? {
                    visit(constructor, a.descriptor);
                }
            }
            if let Some(bytes) = &method.parameter_annotations {
                for a in annotations::read_parameters(&self.pool, bytes)?.into_iter().flatten() {
                    visit(constructor, a.descriptor);
                }
            }
        }
        Ok(())
    }

    /// Enumerate annotated members without repeated name and descriptor searches.
    pub(crate) fn annotated_members(&self, annotation: &str) -> Result<Vec<MethodRef>> {
        let fields = self
            .fields
            .iter()
            .map(|f| (&f.name, &f.descriptor, f.access, &f.visible_annotations));
        let methods = self
            .methods
            .iter()
            .map(|m| (&m.name, &m.descriptor, m.access, &m.visible_annotations));
        let mut members = Vec::new();
        for (name, descriptor, access, attribute) in fields.chain(methods) {
            if let Some(bytes) = attribute
                && access & SYNTHETIC == 0
                && !annotations::read_attribute(&self.pool, bytes, |d| d == annotation)?.is_empty()
            {
                members.push(MethodRef {
                    class: self.name.clone(),
                    name: name.clone(),
                    descriptor: descriptor.clone(),
                });
            }
        }
        Ok(members)
    }

    pub(crate) fn runtime_member_annotations(
        &self,
        name: &str,
        descriptor: &str,
        is_field: bool,
    ) -> Result<Vec<RuntimeAnnotation>> {
        let attribute = if is_field {
            self.fields
                .iter()
                .find(|field| field.name == name && field.descriptor == descriptor)
                .and_then(|field| field.visible_annotations.as_deref())
        } else {
            self.methods
                .iter()
                .find(|method| method.name == name && method.descriptor == descriptor)
                .and_then(|method| method.visible_annotations.as_deref())
        };
        attribute.map_or_else(
            || Ok(Vec::new()),
            |bytes| annotations::read_attribute(&self.pool, bytes, |_| true),
        )
    }

    pub(crate) fn runtime_component_annotations(
        &self,
        component: &RecordComponent,
    ) -> Result<Vec<RuntimeAnnotation>> {
        component.visible_annotations.as_deref().map_or_else(
            || Ok(Vec::new()),
            |bytes| annotations::read_attribute(&self.pool, bytes, |_| true),
        )
    }

    pub(crate) fn methods_with_parameter_annotation(
        &self,
        descriptor: &str,
    ) -> Result<Vec<MethodRef>> {
        let mut result = Vec::new();
        for method in &self.methods {
            if method.access & SYNTHETIC == 0
                && let Some(bytes) = method.parameter_annotations.as_deref()
                && annotations::read_parameters(&self.pool, bytes)?
                    .iter()
                    .flatten()
                    .any(|a| a.descriptor == descriptor)
            {
                result.push(MethodRef {
                    class: self.name.clone(),
                    name: method.name.clone(),
                    descriptor: method.descriptor.clone(),
                });
            }
        }
        Ok(result)
    }

    pub(crate) fn runtime_parameter_annotations(
        &self,
        name: &str,
        descriptor: &str,
    ) -> Result<Option<Vec<Vec<RuntimeAnnotation>>>> {
        self.methods
            .iter()
            .find(|method| method.name == name && method.descriptor == descriptor)
            .and_then(|method| method.parameter_annotations.as_deref())
            .map(|bytes| annotations::read_parameters(&self.pool, bytes))
            .transpose()
    }

    pub(crate) fn annotation_default(&self, method: &Method) -> Result<Option<AnnotationValue>> {
        method
            .annotation_default
            .as_deref()
            .map(|bytes| annotations::read_default(&self.pool, bytes))
            .transpose()
    }

    pub(crate) fn parameter_name_units(&self, method: usize, row: usize) -> Option<Vec<u16>> {
        let &(index, _) = self.methods.get(method)?.parameters.as_ref()?.get(row)?;
        self.pool.entry(index).ok()?.text_units()
    }

    /// Resolve entries when reflection requests them. A malformed name or
    /// modifier does not prevent execution of the method itself.
    pub(crate) fn method_parameters(
        &self,
        name: &str,
        descriptor: &str,
        arity: usize,
    ) -> std::result::Result<Option<Vec<MethodParameter>>, Vec<u16>> {
        let Some(entries) = self
            .methods
            .iter()
            .find(|method| method.name == name && method.descriptor == descriptor)
            .and_then(|method| method.parameters.as_deref())
        else {
            return Ok(None);
        };
        let parameters = entries
            .iter()
            .map(|&(index, access)| {
                let name = if index == 0 {
                    None
                } else {
                    Some(
                        self.pool
                            .entry(index)
                            .ok()
                            .and_then(Constant::text_units)
                            .ok_or_else(|| {
                                "Invalid constant pool index"
                                    .encode_utf16()
                                    .collect::<Vec<_>>()
                            })?,
                    )
                };
                Ok(MethodParameter { name, access })
            })
            .collect::<std::result::Result<Vec<_>, Vec<u16>>>()?;
        if parameters.len() != arity {
            return Err("Wrong number of parameters in MethodParameters attribute"
                .encode_utf16()
                .collect());
        }
        for entry in &parameters {
            if let Some(name) = &entry.name
                && (name.is_empty() || b".;[/".iter().any(|&unit| name.contains(&u16::from(unit))))
            {
                return Err("Invalid parameter name \""
                    .encode_utf16()
                    .chain(name.iter().copied())
                    .chain([u16::from(b'"')])
                    .collect());
            }
            if entry.access & !(FINAL | SYNTHETIC | MANDATED) != 0 {
                return Err("Invalid parameter modifiers".encode_utf16().collect());
            }
        }
        Ok(Some(parameters))
    }

    pub(crate) fn is_inline_literal(&self, index: u16) -> Result<bool> {
        Ok(matches!(
            self.pool.entry(index)?,
            Constant::String(_) | Constant::Number(_)
        ))
    }

    pub fn literal(&self, index: u16) -> Result<Literal> {
        match self.pool.entry(index)? {
            Constant::Number(number) => Ok(Literal::Number(*number)),
            Constant::Class(_) => Ok(Literal::Class(self.pool.class(index)?)),
            Constant::String(text) => self
                .pool
                .entry(*text)?
                .text_units()
                .map(Literal::String)
                .with_context(|| format!("string constant #{index} requires a Utf8 entry")),
            _ => bail!("constant #{index} has an unsupported kind for ldc"),
        }
    }

    pub(crate) fn class_symbol(&self, index: u16) -> Result<String> {
        self.pool.unlinked_class(index)
    }

    pub(crate) fn registers_validation_mapping(&self) -> bool {
        // ServletRegistration.addMapping(String...) does not register
        // validation metadata. Preserve literal reflective lookups.
        self.pool.entries.iter().any(|entry| match *entry {
            Constant::NameAndType(name, desc) => {
                matches!(self.pool.entry(name), Ok(Constant::AsciiText(s)) if &**s == "addMapping")
                    && self.pool.text_ref(desc).is_ok_and(|d| d.starts_with("(Ljava/io/InputStream;)"))
            }
            Constant::String(name) => {
                matches!(self.pool.entry(name), Ok(Constant::AsciiText(s)) if &**s == "addMapping")
            }
            _ => false,
        })
    }

    // Seed the validation supplier walk with exact method references,
    // including handles used by method references and lambda bootstraps.
    pub(crate) fn validation_stream_suppliers(&self) -> impl Iterator<Item = MethodRef> + '_ {
        self.pool.entries.iter().filter_map(|entry| {
            let (Constant::MethodRef(owner, member) | Constant::InterfaceMethodRef(owner, member)) =
                *entry
            else {
                return None;
            };
            let Constant::NameAndType(_, descriptor) = self.pool.entry(member).ok()? else {
                return None;
            };
            let descriptor = self.pool.text_ref(*descriptor).ok()?;
            if !descriptor.ends_with(")Ljava/io/InputStream;")
                && !descriptor.ends_with(")Ljava/io/ByteArrayInputStream;")
            {
                return None;
            }
            let target = self.member_ref(owner, member).ok()?;
            (!target.class.starts_with("java/")).then_some(target)
        })
    }

    pub(crate) fn validation_strings(&self) -> impl Iterator<Item = String> + '_ {
        self.pool.entries.iter().filter_map(|entry| {
            let Constant::String(index) = entry else { return None };
            let units = self.pool.entry(*index).ok()?.text_units()?;
            String::from_utf16(&units).ok()
        })
    }

    pub(crate) fn references_entity_parts(&self) -> bool {
        self.pool.entries.iter().any(|entry| match entry {
            Constant::AsciiText(s) => {
                s.contains("ws/rs/core/EntityPart")
                    || s.contains("ws.rs.core.EntityPart")
                    || s.contains("ws/rs/FormParam")
                    || s.eq_ignore_ascii_case("multipart/form-data")
                    || s.starts_with("MULTIPART_FORM_DATA")
            }
            Constant::Utf16Text(s) => ["EntityPart", "FormParam"].iter().any(|name| {
                s.windows(name.len())
                    .any(|w| w.iter().copied().eq(name.encode_utf16()))
            }),
            _ => false,
        })
    }

    // One pass over the pool, including descriptors and annotation types.
    // A service lookup does not imply executable constraints or vice versa.
    pub(crate) fn validation_references(&self) -> (bool, bool) {
        let mut service = false;
        let mut constraints = false;
        for entry in self.pool.entries.iter() {
            match entry {
                Constant::AsciiText(text) => {
                    service |= text.contains("jakarta/validation/Validator")
                        || text.starts_with("jakarta.validation.Validator");
                    constraints |= text.starts_with("Ljakarta/validation/constraints/")
                        || matches!(
                            text.as_ref(),
                            "Ljakarta/validation/Valid;" | "Ljakarta/validation/Constraint;"
                        );
                }
                Constant::Utf16Text(units) => {
                    service |= units
                        .windows(b"jakarta/validation/Validator".len())
                        .any(|s| {
                            s.iter()
                                .copied()
                                .eq("jakarta/validation/Validator".encode_utf16())
                        });
                }
                _ => {}
            }
            if service && constraints {
                break;
            }
        }
        (service, constraints)
    }

    /// Symbolic owners of member references. Unlike all class constants,
    /// these exclude qualifiers left behind after constant folding.
    pub(crate) fn member_owners(&self) -> impl Iterator<Item = String> + '_ {
        self.pool.entries.iter().filter_map(|entry| match *entry {
            Constant::FieldRef(owner, _)
            | Constant::MethodRef(owner, _)
            | Constant::InterfaceMethodRef(owner, _) => self.pool.class(owner).ok(),
            _ => None,
        })
    }

    /// Resolve class constants as bytecode does, including legacy Jakarta
    /// aliases and linked names. String constants retain their original text.
    pub(crate) fn referenced_classes(&self) -> impl Iterator<Item = String> + '_ {
        self.pool.entries.iter().enumerate().filter_map(|(index, entry)| {
            match entry {
                Constant::Class(_) => self.pool.class(index as u16).ok(),
                _ => None,
            }
        })
    }

    /// A cached JavaBeans descriptor can be changed even without a BeanInfo
    /// provider. Include method handles and literal reflective lookups too.
    pub(crate) fn may_change_bean_accessors(&self) -> bool {
        self.pool.entries.iter().any(|entry| match entry {
            Constant::NameAndType(name, _) | Constant::String(name) => self
                .pool
                .text_ref(*name)
                .map_or(true, |name| matches!(name.as_ref(), "setReadMethod" | "setWriteMethod")),
            _ => false,
        })
    }

    /// Conservative check for directly referenced classes and reflective
    /// construction through Class.newInstance, which needs no Constructor.
    pub(crate) fn may_instantiate_any(&self, targets: &[&str]) -> bool {
        self.pool.entries.iter().any(|entry| match entry {
            Constant::Class(index) => self
                .pool
                .text_ref(*index)
                .map_or(true, |name| targets.contains(&name.as_ref())),
            Constant::NameAndType(name, _) => self
                .pool
                .text_ref(*name)
                .map_or(true, |name| name == "newInstance"),
            _ => false,
        }) || self.may_define_classes()
    }

    /// Runtime class definition can be reached directly, through method
    /// handles, or by looking up and invoking members reflectively.
    pub(crate) fn may_define_classes(&self) -> bool {
        self.methods
            .iter()
            .any(|method| method.access & NATIVE != 0)
            || self.pool.entries.iter().any(|entry| {
                let (Constant::MethodRef(owner, member)
                | Constant::InterfaceMethodRef(owner, member)) = *entry
                else {
                    return false;
                };
                let (Ok(Constant::Class(owner)), Ok(Constant::NameAndType(name, _))) =
                    (self.pool.entry(owner), self.pool.entry(member))
                else {
                    return true;
                };
                let (Ok(owner), Ok(name)) = (self.pool.text_ref(*owner), self.pool.text_ref(*name))
                else {
                    return true;
                };
                matches!(
                    owner.as_ref(),
                    "java/lang/ClassLoader"
                        | "java/security/SecureClassLoader"
                        | "java/net/URLClassLoader"
                        | "java/lang/invoke/MethodHandles"
                        | "java/lang/invoke/MethodHandles$Lookup"
                        | "java/lang/invoke/MethodHandle"
                        | "java/lang/reflect/Method"
                        | "java/lang/reflect/Constructor"
                        | "sun/misc/Unsafe"
                        | "jdk/internal/misc/Unsafe"
                ) || matches!(
                    name.as_ref(),
                    "defineClass" | "defineHiddenClass" | "defineHiddenClassWithClassData"
                )
            })
    }

    /// Resolve a javac bridge to a declaration without executing it.
    /// An invokespecial reference can name a superclass which inherits
    /// the actual method. Never search unrelated interfaces or overloads.
    pub(crate) fn resolve_bridge<T: std::ops::Deref<Target = Self>>(
        &self,
        method: &Method,
        mut lookup: impl FnMut(&str) -> Option<T>,
    ) -> Option<(T, usize)> {
        let (target, inherited) = self.bridge_reference(method)?;
        if !inherited && target.class != self.name {
            return None;
        }
        let next = if inherited { self.super_class.as_deref()? } else { &self.name };
        let mut file = lookup(next)?;
        let mut seen = std::collections::HashSet::new();
        let mut reached_owner = false;
        loop {
            reached_owner |= file.name == target.class;
            if let Some(index) = file.methods.iter().position(|m| {
                m.name == target.name && m.descriptor == target.descriptor
            }) {
                let blocked = PRIVATE | STATIC | SYNTHETIC | if inherited { ABSTRACT } else { 0 };
                return (reached_owner && file.methods[index].access & blocked == 0)
                    .then_some((file, index));
            }
            if !inherited || !seen.insert(file.name.clone()) {
                return None;
            }
            file = lookup(file.super_class.as_deref()?)?;
        }
    }

    fn bridge_reference(&self, method: &Method) -> Option<(MethodRef, bool)> {
        if method.access & (BRIDGE | SYNTHETIC | STATIC) != BRIDGE | SYNTHETIC {
            return None;
        }
        let code = method.code.as_ref()?;
        if !code.handlers.is_empty() {
            return None;
        }
        // aload_0, parameter loads with optional checkcasts, invoke, return.
        let mut bytes = code.bytes.strip_prefix(&[0x2a])?;
        let (index, inherited) = loop {
            bytes = match bytes {
                [0x1a..=0x2d, rest @ ..]
                | [0x15..=0x19, _, rest @ ..]
                | [0xc0, _, _, rest @ ..] => rest,
                [0xb6, a, b, 0xac..=0xb1] | [0xb9, a, b, _, 0, 0xac..=0xb1] => {
                    break (u16::from_be_bytes([*a, *b]), false);
                }
                [0xb7, a, b, 0xac..=0xb1] => {
                    break (u16::from_be_bytes([*a, *b]), true);
                }
                _ => return None,
            };
        };
        let (target, interface) = self.method_ref(index).ok()?;
        (target.name == method.name && !(inherited && interface)).then_some((target, inherited))
    }

    pub fn method_ref(&self, index: u16) -> Result<(MethodRef, bool)> {
        self.method_ref_with_class(index)
            .map(|(method, interface, _)| (method, interface))
    }

    pub(crate) fn method_ref_with_class(&self, index: u16) -> Result<(MethodRef, bool, u16)> {
        let (class, member, interface) = match *self.pool.entry(index)? {
            Constant::MethodRef(class, member) => (class, member, false),
            Constant::InterfaceMethodRef(class, member) => (class, member, true),
            _ => bail!("constant #{index} is not a method reference"),
        };
        Ok((self.member_ref(class, member)?, interface, class))
    }

    pub(crate) fn pool_size(&self) -> usize {
        self.pool.entries.len()
    }

    pub(crate) fn pool_utf8(&self, index: usize) -> Option<Vec<u16>> {
        self.pool.entries.get(index)?.text_units()
    }

    // The tag and two raw operands retain pool indices, reserved slots and
    // floating-point bit patterns without resolving a bootstrap method.
    pub(crate) fn pool_record(&self, index: usize) -> Option<[i32; 3]> {
        use Constant::*;
        let wide = |tag, bits: u64| [tag, bits as i32, (bits >> 32) as i32];
        let pair = |tag, a: u16, b: u16| [tag, i32::from(a), i32::from(b)];
        Some(match *self.pool.entries.get(index)? {
            Reserved => [0; 3],
            AsciiText(_) | Utf16Text(_) => [1, 0, 0],
            Number(self::Number::Int(n)) => [3, n, 0],
            Number(self::Number::Float(n)) => [4, n as i32, 0],
            Number(self::Number::Long(n)) => wide(5, n as u64),
            Number(self::Number::Double(n)) => wide(6, n),
            Class(i) => pair(7, i, 0),
            String(i) => pair(8, i, 0),
            FieldRef(a, b) => pair(9, a, b),
            MethodRef(a, b) => pair(10, a, b),
            InterfaceMethodRef(a, b) => pair(11, a, b),
            NameAndType(a, b) => pair(12, a, b),
            MethodHandle(kind, i) => pair(15, u16::from(kind), i),
            MethodType(i) => pair(16, i, 0),
            Dynamic(a, b) => pair(17, a, b),
            InvokeDynamic(a, b) => pair(18, a, b),
            Module(i) => pair(19, i, 0),
            Package(i) => pair(20, i, 0),
        })
    }

    pub(crate) fn bootstrap_count(&self) -> usize {
        self.bootstraps.len()
    }

    pub(crate) fn bootstrap_record(&self, index: usize) -> Option<(u16, &[u16])> {
        let row = self.bootstraps.get(index)?;
        Some((row.handle, &row.arguments))
    }

    pub(crate) fn bootstrap_index(&self, index: u16) -> Option<u16> {
        match *self.pool.entry(index).ok()? {
            Constant::InvokeDynamic(i, _) | Constant::Dynamic(i, _) => Some(i),
            _ => None,
        }
    }

    pub fn dynamic_call(&self, index: u16) -> Result<DynamicCall<'_>> {
        let Constant::InvokeDynamic(bootstrap, member) = *self.pool.entry(index)? else {
            bail!("constant #{index} is not an InvokeDynamic");
        };
        self.dynamic_site(bootstrap, member)
    }

    pub(crate) fn dynamic_constant(&self, index: u16) -> Result<Option<DynamicCall<'_>>> {
        let Constant::Dynamic(bootstrap, member) = *self.pool.entry(index)? else {
            return Ok(None);
        };
        self.dynamic_site(bootstrap, member).map(Some)
    }

    fn dynamic_site(&self, bootstrap: u16, member: u16) -> Result<DynamicCall<'_>> {
        let Constant::NameAndType(name, descriptor) = *self.pool.entry(member)? else {
            bail!("constant #{member} must be a NameAndType");
        };
        let name = self.pool.text(name)?;
        ensure!(
            !name.starts_with('<'),
            "invalid dynamic constant or call site name"
        );
        let bootstrap = self
            .bootstraps
            .get(usize::from(bootstrap))
            .context("invalid BootstrapMethods index")?;
        let (handle, bootstrap_class_index) = self.method_handle_with_class(bootstrap.handle)?;
        Ok(DynamicCall {
            name,
            descriptor: self.pool.descriptor(descriptor)?,
            bootstrap: handle.target,
            bootstrap_class_index,
            handle_kind: handle.kind,
            interface: handle.interface,
            arguments: &bootstrap.arguments,
        })
    }

    pub fn method_handle(&self, index: u16) -> Result<MethodHandle> {
        self.method_handle_with_class(index)
            .map(|(handle, _)| handle)
    }

    pub(crate) fn method_handle_with_class(&self, index: u16) -> Result<(MethodHandle, u16)> {
        let Constant::MethodHandle(kind, target) = *self.pool.entry(index)? else {
            bail!("constant #{index} is not a MethodHandle");
        };
        let (target, interface, class_index) = match kind {
            1..=4 => {
                let (field, class_index) = self.field_ref_with_class(target)?;
                (field, false, class_index)
            }
            5..=9 => self.method_ref_with_class(target)?,
            _ => bail!("invalid method handle kind {kind}"),
        };
        Ok((
            MethodHandle {
                kind,
                target,
                interface,
            },
            class_index,
        ))
    }

    pub fn method_type(&self, index: u16) -> Result<String> {
        self.method_type_constant(index)?
            .with_context(|| format!("constant #{index} is not a MethodType"))
    }

    pub(crate) fn is_method_handle_constant(&self, index: u16) -> Result<bool> {
        Ok(matches!(
            self.pool.entry(index)?,
            Constant::MethodHandle(..)
        ))
    }

    pub fn method_type_constant(&self, index: u16) -> Result<Option<String>> {
        match *self.pool.entry(index)? {
            Constant::MethodType(descriptor) => self.pool.descriptor(descriptor).map(Some),
            _ => Ok(None),
        }
    }

    pub fn class_ref(&self, index: u16) -> Result<String> {
        self.pool.class(index)
    }

    pub fn field_ref(&self, index: u16) -> Result<FieldRef> {
        self.field_ref_with_class(index).map(|(field, _)| field)
    }

    pub(crate) fn field_ref_with_class(&self, index: u16) -> Result<(FieldRef, u16)> {
        let Constant::FieldRef(class, member) = *self.pool.entry(index)? else {
            bail!("constant #{index} is not a field reference");
        };
        Ok((self.member_ref(class, member)?, class))
    }

    fn member_ref(&self, class: u16, member: u16) -> Result<MethodRef> {
        let Constant::NameAndType(name, descriptor) = *self.pool.entry(member)? else {
            bail!("constant #{member} must be a NameAndType");
        };
        Ok(MethodRef {
            class: self.pool.class(class)?,
            name: self.pool.text(name)?,
            descriptor: self.pool.descriptor(descriptor)?,
        })
    }
}

enum AttributeOwner {
    Class,
    Field,
    Method,
    RecordComponent,
}

fn read_signature(
    pool: &Pool,
    signature: &mut Option<String>,
    bytes: &[u8],
    checks: &format::MemberChecks<'_>,
    owner: AttributeOwner,
) -> Result<()> {
    use AttributeOwner::*;
    let invalid = |reason| ClassFormatFailure::InClass(reason, checks.class.into());
    if signature.is_some() && !checks.java8 {
        let suffix = match owner {
            Class => "",
            Field => " for field",
            Method => " for method",
            RecordComponent => " for record component",
        };
        bail!(invalid(format!("Multiple Signature attributes{suffix}")));
    }
    let len = bytes.len();
    ensure!(
        len == 2,
        invalid(match owner {
            Class => format!("Wrong Signature attribute length {len}"),
            Field => format!("Wrong size {len} for field's Signature attribute"),
            _ => format!("Invalid Signature attribute length {len}"),
        })
    );
    let index = Reader::new(bytes).u16()?;
    // Generic type grammar is checked lazily by reflection.
    let text = pool.text(index).with_context(|| {
        invalid(match owner {
            Class => format!("Invalid constant pool index {index} in Signature attribute"),
            _ => format!("Invalid Signature attribute at constant pool index {index}"),
        })
    })?;
    *signature = Some(if pool.remap_servlet {
        map_jakarta_types(text, pool.aliases.as_ref())
    } else {
        text
    });
    Ok(())
}

// Invisible annotations are not exposed by reflection. We still need to
// remember their presence to validate subsequent attributes of the same kind.
#[derive(Default)]
struct AnnotationAttributes {
    visible: Option<Vec<u8>>,
    types: Option<Vec<u8>>,
    parameters: Option<Vec<u8>>,
    default_value: Option<Vec<u8>>,
    invisible: bool,
    invisible_types: bool,
    invisible_parameters: bool,
}

impl AnnotationAttributes {
    fn read(
        &mut self,
        name: &str,
        bytes: &[u8],
        checks: &format::MemberChecks<'_>,
        owner: AttributeOwner,
    ) -> Result<()> {
        use AttributeOwner::*;
        if checks.major < 49 {
            return Ok(());
        }
        let method = matches!(owner, Method);
        let (duplicate, type_use) = match name {
            "RuntimeVisibleAnnotations" => (self.visible.replace(bytes.to_vec()).is_some(), false),
            "RuntimeInvisibleAnnotations" => (std::mem::replace(&mut self.invisible, true), false),
            "RuntimeVisibleTypeAnnotations" => (self.types.replace(bytes.to_vec()).is_some(), true),
            "RuntimeInvisibleTypeAnnotations" => {
                (std::mem::replace(&mut self.invisible_types, true), true)
            }
            "RuntimeVisibleParameterAnnotations" if method => {
                (self.parameters.replace(bytes.to_vec()).is_some(), false)
            }
            "RuntimeInvisibleParameterAnnotations" if method => (
                std::mem::replace(&mut self.invisible_parameters, true),
                false,
            ),
            "AnnotationDefault" if method => {
                (self.default_value.replace(bytes.to_vec()).is_some(), false)
            }
            _ => return Ok(()),
        };
        if duplicate && (type_use || !checks.java8) {
            let suffix = match owner {
                Class => "",
                Field => " for field",
                Method => " for method",
                RecordComponent => " for Record component",
            };
            bail!(ClassFormatFailure::InClass(
                format!("Multiple {name} attributes{suffix}"),
                checks.class.into()
            ));
        }
        Ok(())
    }
}

fn read_record(
    pool: &Pool,
    input: &mut Reader<'_>,
    checks: &format::MemberChecks<'_>,
    base: usize,
    mut model: Option<&mut ModelAttributes>,
) -> Result<Vec<RecordComponent>> {
    let invalid = |index, kind: &str| {
        ClassFormatFailure::InClass(
            format!("Invalid constant pool index {index} for {kind} in Record attribute"),
            checks.class.into(),
        )
    };
    (0..input.u16()?)
        .map(|ordinal| {
            if let Some(m) = model.as_mut() {
                m.components.push(Vec::new());
            }
            let index = input.u16()?;
            let name = pool.text(index).with_context(|| invalid(index, "name"))?;
            let name_index = index;
            let index = input.u16()?;
            if let Some(m) = model.as_mut() {
                m.component_indices.push([name_index, index]);
            }
            let descriptor = pool
                .descriptor(index)
                .with_context(|| invalid(index, "descriptor"))?;
            checks.variable(&name, &descriptor)?;
            let mut signature = None;
            let mut annotations = AnnotationAttributes::default();
            let singleton_mask = model.as_ref().and_then(|m| m.singleton_mask);
            attributes_with_input(pool, input, singleton_mask, |attribute, name_index, bytes, _, status| {
                if let Some(m) = model.as_mut() {
                    let status = AttributeStatus { payload_offset: base + status.payload_offset, ..status };
                    m.record(ModelOwner::Component(usize::from(ordinal)), pool, attribute, name_index, bytes, status)?;
                    if status.duplicate { return Ok(()); }
                }
                if attribute == "Signature" {
                    read_signature(
                        pool,
                        &mut signature,
                        bytes,
                        checks,
                        AttributeOwner::RecordComponent,
                    )?;
                } else {
                    annotations.read(attribute, bytes, checks, AttributeOwner::RecordComponent)?;
                }
                Ok(())
            })?;
            Ok(RecordComponent {
                name,
                descriptor,
                signature,
                visible_annotations: annotations.visible,
                visible_type_annotations: annotations.types,
            })
        })
        .collect()
}

fn member(
    pool: &Pool,
    input: &mut Reader<'_>,
    indices: Option<&mut Vec<[u16; 2]>>,
) -> Result<(u16, String, String)> {
    let access = input.u16()?;
    let name_index = input.u16()?;
    let name = pool.text(name_index)?;
    let descriptor_index = input.u16()?;
    let descriptor = pool.descriptor(descriptor_index)?;
    if let Some(indices) = indices {
        indices.push([name_index, descriptor_index]);
    }
    Ok((access, name, descriptor))
}

/// Returns classfile declarations for the class identity in `this_class`.
/// Concrete declarations need a Code attribute to be valid on a JVM.
#[cfg(test)]
pub(crate) fn declaration_stub(bytes: &[u8]) -> Result<Vec<u8>> {
    declaration_stub_impl(bytes, &[])
}

pub fn bound_declaration_stub(bytes: &[u8]) -> Result<Vec<u8>> {
    match declaration_stub_impl(bytes, &unjw_crypto::sha256(bytes)?) {
        // Resource indexing also visits unused dependencies. If no declaration
        // can be decoded, expose only an invalid header, never the method bodies.
        Err(error) if error.is::<ClassFormatFailure>() => Ok(bytes[..bytes.len().min(8)].to_vec()),
        result => result,
    }
}

fn declaration_stub_impl(bytes: &[u8], binding_bytes: &[u8]) -> Result<Vec<u8>> {
    let mut input = Reader::new(bytes);
    let magic = input.u32()?;
    ensure!(magic == 0xcafebabe, ClassFormatFailure::Magic(magic));
    input.bytes(4)?;
    let pool = Pool::read(&mut input)?;
    let body = input.offset();
    let binding = pool
        .entries
        .iter()
        .position(|entry| matches!(entry, Constant::AsciiText(text) if &**text == RUNTIME_BINDING));
    let binding = if let Some(index) = binding {
        index as u16
    } else {
        pool.entries.len() as u16
    };
    let extended = usize::from(binding) == pool.entries.len();
    let count = (pool.entries.len() as u16)
        .checked_add(u16::from(extended))
        .context("no room for runtime binding in constant pool")?;
    let mut stub = bytes[..8].to_vec();
    stub.extend_from_slice(&count.to_be_bytes());
    stub.extend_from_slice(&bytes[10..body]);
    if extended {
        stub.push(1); // CONSTANT_Utf8
        stub.extend_from_slice(&(RUNTIME_BINDING.len() as u16).to_be_bytes());
        stub.extend_from_slice(RUNTIME_BINDING.as_bytes());
    }

    input.bytes(6)?; // access_flags, this_class, super_class
    let interfaces = usize::from(input.u16()?);
    input.bytes(2 * interfaces)?;
    for _ in 0..input.u16()? {
        input.bytes(6)?;
        attributes(&pool, &mut input, |_, _| Ok(()))?;
    }
    let methods = input.u16()?;
    stub.extend_from_slice(&bytes[body..input.offset()]);
    for _ in 0..methods {
        let member = input.offset();
        input.u16()?;
        let initializer = pool.text_ref(input.u16()?)? == "<clinit>";
        input.u16()?;
        let count = input.u16()?;
        stub.extend_from_slice(&bytes[member..input.offset()]);
        for _ in 0..count {
            let attribute = input.offset();
            let name = input.u16()?;
            let length = input.u32()? as usize;
            let data = input.bytes(length)?;
            if pool.text_ref(name)? != "Code" {
                stub.extend_from_slice(&bytes[attribute..input.offset()]);
                continue;
            }
            let mut original = Reader::new(data);
            original.u16()?;
            let locals = original.u16()?;
            let code: &[u8] = if initializer { &[0xb1] } else { &[0x01, 0xbf] };
            stub.extend_from_slice(&name.to_be_bytes());
            stub.extend_from_slice(&(12 + code.len() as u32).to_be_bytes());
            stub.extend_from_slice(&u16::from(!initializer).to_be_bytes());
            stub.extend_from_slice(&locals.to_be_bytes());
            stub.extend_from_slice(&(code.len() as u32).to_be_bytes());
            stub.extend_from_slice(code);
            stub.extend_from_slice(&[0; 4]); // exception table count and nested attribute count
        }
    }
    let class_attributes = input.offset();
    let mut check = Reader::new(&bytes[class_attributes..]);
    let mut marked = false;
    attributes(&pool, &mut check, |name, _| {
        marked |= name == RUNTIME_BINDING;
        Ok(())
    })?;
    if !check.is_empty() && !binding_bytes.is_empty() {
        // A malformed declaration must never acquire an implementation binding.
        return Ok(bytes[..8].to_vec());
    }
    check.finish()?;
    let count = input
        .u16()?
        .checked_add(u16::from(!marked))
        .context("no room for runtime binding attribute")?;
    stub.extend_from_slice(&count.to_be_bytes());
    stub.extend_from_slice(&bytes[input.offset()..]);
    if !marked {
        stub.extend_from_slice(&binding.to_be_bytes());
        stub.extend_from_slice(&(binding_bytes.len() as u32).to_be_bytes());
        stub.extend_from_slice(binding_bytes);
    }
    Ok(stub)
}

fn attributes(
    pool: &Pool,
    input: &mut Reader<'_>,
    mut visit: impl FnMut(&str, &[u8]) -> Result<()>,
) -> Result<()> {
    attributes_with_input(pool, input, None, |name, _, data, _, _| visit(name, data))
}

fn attributes_with_input(
    pool: &Pool,
    input: &mut Reader<'_>,
    singleton_mask: Option<fn(&str) -> u64>,
    mut visit: impl FnMut(&str, u16, &[u8], &[u8], AttributeStatus) -> Result<()>,
) -> Result<()> {
    // A separate set per attribute table, keyed by kind rather than pool index.
    let mut seen = 0u64;
    for _ in 0..input.u16()? {
        let name_index = input.u16()?;
        let name = pool.text_ref(name_index)?;
        let length = input.u32()? as usize;
        let remaining = input.rest;
        let mask = singleton_mask.map_or(0, |key| key(&name));
        let repeated = seen & mask != 0;
        seen |= mask;
        let payload = input.bytes(length)?;
        if singleton_mask.is_some() {
            // Advance the enclosing cursor by the declared length, even when
            // the API decoder can read a shorter complete body.
            let size = attribute_size::measure(&name, payload);
            let status = AttributeStatus {
                payload_offset: input.offset() - length,
                duplicate: repeated,
                wrong_length: !matches!(size, Ok(n) if n == length),
            };
            let body = payload.get(..size.unwrap_or(length)).unwrap_or(payload);
            visit(&name, name_index, body, body, status)?;
        } else {
            visit(&name, name_index, payload, remaining, AttributeStatus::default())?;
        }
    }
    Ok(())
}

fn read_code(
    pool: &Pool,
    remaining: &[u8],
    declared_length: usize,
    checks: &format::MemberChecks<'_>,
    singleton_mask: Option<fn(&str) -> u64>,
    base: usize,
    mut model: Option<&mut ModelCode>,
) -> Result<Code> {
    let invalid = |reason| ClassFormatFailure::InClass(reason, checks.class.into());
    // Like Exceptions, Code is decoded from an independent classfile cursor.
    // Check its declared size after parsing the nested attributes.
    let mut input = Reader::new(remaining);
    let max_stack = input.u16()?;
    let max_locals = input.u16()?;
    let length = input.u32()? as usize;
    ensure!(
        (1..=65_535).contains(&length),
        invalid(format!("Invalid method Code length {length}"))
    );
    let bytes = input.bytes(length)?.to_vec();
    let handlers = (0..input.u16()?)
        .map(|_| {
            let start = usize::from(input.u16()?);
            let end = usize::from(input.u16()?);
            let target = usize::from(input.u16()?);
            let class = input.u16()?;
            ensure!(
                start < end && end <= length,
                invalid("Illegal exception table range".into())
            );
            ensure!(
                target < length,
                invalid("Illegal exception table handler".into())
            );
            ensure!(
                class == 0
                    || matches!(
                        pool.entries.get(usize::from(class)),
                        Some(Constant::Class(_))
                    ),
                invalid("Catch type in exception table has bad constant type".into())
            );
            if let Some(meta) = model.as_mut() {
                meta.catch_types.push(class);
            }
            Ok(ExceptionHandler {
                start,
                end,
                target,
                class: (class != 0).then(|| pool.class(class)).transpose()?,
            })
        })
        .collect::<Result<_>>()?;
    let mut stack_map = None;
    let mut lines = Vec::new();
    let mut local_names = Vec::new();
    let mut seen_locals = std::collections::HashSet::new();
    attributes_with_input(pool, &mut input, singleton_mask, |name, name_index, bytes, _, status| {
        if let Some(m) = model.as_mut() {
            if m.retain_bytes.is_some_and(|keep| keep(name)) {
                m.raw.insert(m.attributes.len(), bytes.to_vec());
            }
            let status = AttributeStatus { payload_offset: base + status.payload_offset, ..status };
            m.attributes.push(ModelAttribute::new(name, name_index, bytes, status));
            m.debug_ranges.push(0..0);
            if status.duplicate { return Ok(()); }
            if matches!(name, "RuntimeVisibleTypeAnnotations" | "RuntimeInvisibleTypeAnnotations") {
                let mut indices = Vec::new();
                let types = annotations::code_types(pool, bytes, length, &mut |index| indices.push(index))?;
                for item in &types {
                    if item.ordinal >= 13 {
                        m.type_labels.push(usize::from(item.first));
                    }
                    for &(start, end, _) in &item.ranges {
                        m.type_labels.extend([usize::from(start), usize::from(end)]);
                    }
                }
                m.type_annotations.push((name == "RuntimeVisibleTypeAnnotations", types, indices));
            }

        }
        if name == "StackMapTable" && checks.major >= 50 {
            ensure!(
                stack_map.replace(bytes.to_vec()).is_none(),
                invalid("Multiple StackMapTable attributes".into())
            );
        }
        if name == "LocalVariableTable" || (name == "LocalVariableTypeTable" && checks.major >= 49)
        {
            let mut table = Reader::new(bytes);
            let count = table.u16()?;
            ensure!(
                bytes.len() == 2 + usize::from(count) * 10,
                invalid(format!("{name} has wrong length"))
            );
            if let Some(m) = model.as_mut() {
                let start = m.variables.len();
                *m.debug_ranges.last_mut().unwrap() = start..start + usize::from(count);
            }
            for _ in 0..count {
                let start = usize::from(table.u16()?);
                let span = usize::from(table.u16()?);
                let end = start + span;
                ensure!(
                    start < length,
                    invalid(format!("Invalid start_pc {start} in {name}"))
                );
                ensure!(
                    end <= length,
                    invalid(format!("Invalid length {span} in {name}"))
                );
                let name_index = table.u16()?;
                let signature_index = table.u16()?;
                let slot = table.u16()?;
                let variable = pool.text_ref(name_index).with_context(|| {
                    invalid(format!(
                        "Name index {name_index} in {name} has bad constant type"
                    ))
                })?;
                let signature = pool.text_ref(signature_index).with_context(|| {
                    invalid(format!(
                        "Signature index {signature_index} in {name} has bad constant type"
                    ))
                })?;
                if let Some(m) = model.as_mut() {
                    m.variables.push(ModelVariable {
                        name_index,
                        descriptor_index: signature_index,
                        generic: name == "LocalVariableTypeTable",
                        slot,
                        start,
                        end,
                        name: variable.to_string(),
                        descriptor: signature.to_string(),
                    });
                }
                // Generic signatures carry type variables. Their erased descriptors
                // and slot widths are recorded in the LocalVariableTable.
                let width = if name == "LocalVariableTable" {
                    checks.variable(&variable, &signature)?
                } else {
                    1
                };
                ensure!(
                    usize::from(slot) + width <= usize::from(max_locals),
                    invalid(format!("Invalid index {slot} in {name}"))
                );
                if name == "LocalVariableTable" {
                    ensure!(
                        checks.major < 49 || seen_locals.insert((slot, start, end, name_index)),
                        invalid(format!(
                            "Duplicated LocalVariableTable attribute entry for '{variable}'"
                        ))
                    );
                    local_names.push((slot, start..end, variable.into_owned()));
                }
            }
        }
        if name == "CharacterRangeTable" && let Some(m) = model.as_mut() {
            let mut table = Reader::new(bytes);
            let count = usize::from(table.u16()?);
            ensure!(
                bytes.len() == 2 + count * 14,
                invalid("CharacterRangeTable attribute has wrong length".into())
            );
            let start = m.character_ranges.len();
            *m.debug_ranges.last_mut().unwrap() = start..start + count;
            for _ in 0..count {
                m.character_ranges.push(ModelCharacterRange {
                    start: table.u16()?,
                    end: table.u16()?,
                    source_start: table.u32()? as i32,
                    source_end: table.u32()? as i32,
                    flags: table.u16()?,
                });
            }
        }
        if name == "LineNumberTable" {
            let mut table = Reader::new(bytes);
            let count = table.u16()?;
            ensure!(
                bytes.len() == 2 + usize::from(count) * 4,
                invalid("LineNumberTable attribute has wrong length".into())
            );
            if let Some(m) = model.as_mut() {
                let start = m.raw_lines.len();
                *m.debug_ranges.last_mut().unwrap() = start..start + usize::from(count);
            }
            for _ in 0..count {
                let start = usize::from(table.u16()?);
                ensure!(
                    start < length,
                    invalid("Invalid pc in LineNumberTable".into())
                );
                let line = table.u16()?;
                if let Some(m) = model.as_mut() {
                    m.raw_lines.push((start as u16, line));
                }
                lines.push((start, line));
            }
        }
        Ok(())
    })?;
    ensure!(
        input.offset() == declared_length,
        invalid("Code segment has wrong length".into())
    );
    lines.sort_by_key(|&(offset, _)| offset);
    Ok(Code {
        max_stack,
        max_locals,
        bytes,
        handlers,
        stack_map,
        lines,
        local_names,
    })
}

enum Constant {
    Reserved,
    AsciiText(Box<str>),
    Utf16Text(Box<[u16]>),
    Number(Number),
    Class(u16),
    String(u16),
    FieldRef(u16, u16),
    MethodRef(u16, u16),
    InterfaceMethodRef(u16, u16),
    NameAndType(u16, u16),
    MethodHandle(u8, u16),
    MethodType(u16),
    Dynamic(u16, u16),
    InvokeDynamic(u16, u16),
    Module(u16),
    Package(u16),
}

impl Constant {
    fn loadable(&self) -> bool {
        matches!(
            self,
            Self::Number(_)
                | Self::String(_)
                | Self::Class(_)
                | Self::MethodHandle(..)
                | Self::MethodType(_)
                | Self::Dynamic(..)
        )
    }

    fn text_units(&self) -> Option<Vec<u16>> {
        match self {
            Self::AsciiText(text) => Some(text.bytes().map(u16::from).collect()),
            Self::Utf16Text(text) => Some(text.to_vec()),
            _ => None,
        }
    }
}

pub(crate) type JakartaAliases = Arc<BTreeMap<String, String>>;

/// Binary names in deployment metadata bypass the class file constant pool.
#[derive(Clone, Copy)]
pub(crate) struct JakartaNamespace<'a> {
    pub(crate) enabled: bool,
    pub(crate) aliases: Option<&'a JakartaAliases>,
}

impl JakartaNamespace<'_> {
    pub(crate) fn binary_name(self, name: &str) -> String {
        if self.enabled && name.starts_with("javax.") {
            if let Some(suffix) = jakarta_suffix(name, '.') {
                return format!("jakarta.{suffix}");
            }
            if let Some(mapped) = self.aliases.and_then(|a| a.get(&name.replace('.', "/"))) {
                return mapped.replace('/', ".");
            }
        }
        name.to_owned()
    }
}

struct Pool {
    aliases: Option<JakartaAliases>,
    entries: Vec<Constant>,
    remap_servlet: bool,
    linked_names: Option<Arc<HashMap<String, String>>>,
    hidden_this: Option<(u16, String)>,
}

impl Pool {
    fn read(input: &mut Reader<'_>) -> Result<Self> {
        Self::read_for_version(input, None)
    }

    fn read_for_version(
        input: &mut Reader<'_>,
        version: Option<(u16, JavaVersion)>,
    ) -> Result<Self> {
        let count = usize::from(input.u16()?);
        ensure!(count != 0, ClassFormatFailure::EmptyPool);
        let mut pool = Vec::with_capacity(count);
        pool.push(Constant::Reserved);
        while pool.len() < count {
            let tag = input.u8()?;
            if let Some((major, release)) = version {
                match tag {
                    17 if release == JavaVersion::Java8 => {
                        bail!(ClassFormatFailure::UnknownTag(tag, pool.len()))
                    }
                    19 | 20 if major < 53 => bail!(ClassFormatFailure::UnknownTag(tag, pool.len())),
                    15 | 16 | 18 if major < 51 => bail!(ClassFormatFailure::TagVersion(tag)),
                    17 if major < 55 => bail!(ClassFormatFailure::TagVersion(tag)),
                    _ => {}
                }
            }
            let entry = match tag {
                1 => {
                    let length = usize::from(input.u16()?);
                    let bytes = input.bytes(length)?;
                    if bytes.is_ascii() && !bytes.contains(&0) {
                        Constant::AsciiText(std::str::from_utf8(bytes)?.into())
                    } else {
                        Constant::Utf16Text(
                            modified_utf8(bytes)
                                .context(ClassFormatFailure::InvalidUtf8)?
                                .into_boxed_slice(),
                        )
                    }
                }
                3 => Constant::Number(Number::Int(input.u32()? as i32)),
                4 => Constant::Number(Number::Float(input.u32()?)),
                5 => Constant::Number(Number::Long(input.u64()? as i64)),
                6 => Constant::Number(Number::Double(input.u64()?)),
                7 => Constant::Class(input.u16()?),
                8 => Constant::String(input.u16()?),
                9 => Constant::FieldRef(input.u16()?, input.u16()?),
                10 => Constant::MethodRef(input.u16()?, input.u16()?),
                11 => Constant::InterfaceMethodRef(input.u16()?, input.u16()?),
                12 => Constant::NameAndType(input.u16()?, input.u16()?),
                16 => Constant::MethodType(input.u16()?),
                19 => Constant::Module(input.u16()?),
                20 => Constant::Package(input.u16()?),
                17 => Constant::Dynamic(input.u16()?, input.u16()?),
                18 => Constant::InvokeDynamic(input.u16()?, input.u16()?),
                15 => Constant::MethodHandle(input.u8()?, input.u16()?),
                _ => bail!(ClassFormatFailure::UnknownTag(tag, pool.len())),
            };
            pool.push(entry);
            if matches!(tag, 5 | 6) {
                ensure!(
                    pool.len() < count,
                    ClassFormatFailure::MissingSlot(pool.len() - 1)
                );
                pool.push(Constant::Reserved);
            }
        }
        Ok(Self {
            entries: pool,
            remap_servlet: false,
            aliases: None,
            linked_names: None,
            hidden_this: None,
        })
    }

    fn entry(&self, index: u16) -> Result<&Constant> {
        self.entries
            .get(usize::from(index))
            .filter(|entry| !matches!(entry, Constant::Reserved))
            .with_context(|| format!("invalid constant pool index #{index}"))
    }

    fn text(&self, index: u16) -> Result<String> {
        Ok(self.text_ref(index)?.into_owned())
    }

    fn text_ref(&self, index: u16) -> Result<Cow<'_, str>> {
        match self.entry(index)? {
            Constant::AsciiText(text) => Ok(Cow::Borrowed(text)),
            Constant::Utf16Text(text) => String::from_utf16(text)
                .map(Cow::Owned)
                .with_context(|| format!("invalid Unicode in metadata at constant #{index}")),
            _ => bail!("constant #{index} must be Utf8"),
        }
    }

    fn unlinked_class(&self, index: u16) -> Result<String> {
        let Constant::Class(name) = *self.entry(index)? else {
            bail!("constant #{index} must be Class")
        };
        let name = self.text(name)?;
        if self.remap_servlet {
            if let Some(suffix) = jakarta_suffix(&name, '/') {
                return Ok(format!("jakarta/{suffix}"));
            }
            if let Some(mapped) = self.aliases.as_ref().and_then(|a| a.get(&name)) {
                return Ok(mapped.clone());
            }
            if name.starts_with('[') {
                return Ok(map_jakarta_types(name, self.aliases.as_ref()));
            }
        }
        Ok(name)
    }

    fn class(&self, index: u16) -> Result<String> {
        let name = self.unlinked_class(index)?;
        // Defining a hidden class redirects the Class entry at this_class.
        // Other Class entries and descriptors can still name the ordinary type.
        if let Some((this_class, hidden_name)) = &self.hidden_this
            && index == *this_class
        {
            return Ok(hidden_name.clone());
        }
        let Some(names) = &self.linked_names else {
            return Ok(name);
        };
        if name.starts_with('[') {
            return Ok(map_descriptor_names(&name, names));
        }
        Ok(names.get(&name).cloned().unwrap_or(name))
    }

    fn descriptor(&self, index: u16) -> Result<String> {
        let mut descriptor = self.text(index)?;
        if self.remap_servlet {
            descriptor = map_jakarta_types(descriptor, self.aliases.as_ref());
        }
        Ok(if let Some(names) = &self.linked_names {
            map_descriptor_names(&descriptor, names)
        } else {
            descriptor
        })
    }
}

pub(crate) fn map_descriptor_names(descriptor: &str, names: &HashMap<String, String>) -> String {
    let mut mapped = String::with_capacity(descriptor.len());
    for part in descriptor.split_inclusive(';') {
        if let Some((prefix, name)) = part.strip_suffix(';').and_then(|part| part.split_once('L'))
            && let Some(replacement) = names.get(name)
        {
            mapped.push_str(prefix);
            mapped.push('L');
            mapped.push_str(replacement);
            mapped.push(';');
        } else {
            mapped.push_str(part);
        }
    }
    mapped
}

// Descriptors and Signature attributes also contain nested type arguments.
// Rewrite only class-type tokens, never UTF-8 constants shared with literals.
#[cfg(test)]
fn remap_jakarta_types(text: String) -> String {
    map_jakarta_types(text, None)
}

fn map_jakarta_types(text: String, aliases: Option<&JakartaAliases>) -> String {
    if !text.contains("Ljavax/") {
        return text;
    }
    let mut mapped = String::with_capacity(text.len());
    let mut start = 0;
    for (pos, _) in text.match_indices("Ljavax/") {
        // Skip preceding primitive parameters back to a type boundary.
        // A single tag can also be part of a name such as app/ILjavax/.
        let prefix = text.as_bytes()[..pos]
            .iter()
            .rev()
            .find(|byte| !b"BCDFIJSZ".contains(byte));
        if prefix.is_some_and(|byte| !b"()[;<>:+-*^".contains(byte)) {
            continue;
        }
        let candidate = text[pos + 1..].split([';', '<', '.']).next().unwrap();
        if jakarta_suffix(candidate, '/').is_some()
            || aliases.is_some_and(|a| a.contains_key(candidate))
        {
            mapped.push_str(&text[start..pos + 1]);
            mapped.push_str("jakarta");
            start = pos + 1 + "javax".len();
        }
    }
    if start == 0 {
        return text;
    }
    mapped.push_str(&text[start..]);
    mapped
}

pub(crate) fn jakarta_suffix(name: &str, separator: char) -> Option<&str> {
    let suffix = name.strip_prefix("javax")?.strip_prefix(separator)?;
    let (package, rest) = suffix.split_once(separator)?;
    // Keep java.compiler's javax.annotation.processing and unrelated JSR-305 types.
    let subpackage = rest.split_once(separator).map(|(p, _)| p);
    // Jakarta EE namespaces only. In particular javax.transaction.xa,
    // javax.security.auth and Java SE XML APIs retain their JVM names.
    (matches!(
        package,
        "servlet"
            | "json"
            | "inject"
            | "enterprise"
            | "interceptor"
            | "activation"
            | "batch"
            | "decorator"
            | "ejb"
            | "el"
            | "faces"
            | "jms"
            | "mail"
            | "persistence"
            | "resource"
            | "validation"
            | "websocket"
            | "jws"
    ) || package == "ws" && subpackage == Some("rs")
        || package == "transaction" && subpackage.is_none()
        || package == "xml" && matches!(subpackage, Some("bind" | "soap" | "ws"))
        || package == "security" && matches!(subpackage, Some("enterprise" | "jacc"))
        || package == "security" && rest.split(separator).take(2).eq(["auth", "message"])
        || package == "annotation" && matches!(subpackage, Some("security" | "sql"))
        || crate::wasm::runtime_jakarta_alias(name.strip_suffix(';').unwrap_or(name)))
    .then_some(suffix)
}

#[cfg(test)]
mod method_parameter_tests {
    use super::{ABSTRACT, ClassFile, JavaVersion, PUBLIC};

    #[test]
    fn empty_parameter_table_depends_on_the_runtime_release() {
        let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 8];
        for name in [
            "Probe",
            "java/lang/Object",
            "run",
            "(I)V",
            "MethodParameters",
        ] {
            bytes.push(1);
            bytes.extend((name.len() as u16).to_be_bytes());
            bytes.extend(name.bytes());
        }
        bytes.extend([7, 0, 1, 7, 0, 2]); // Class constants for Probe and Object.
        for value in [
            PUBLIC | ABSTRACT,
            6,
            7,
            0,
            0,
            1,
            PUBLIC | ABSTRACT,
            3,
            4,
            1,
            5,
        ] {
            bytes.extend(value.to_be_bytes());
        }
        bytes.extend([0, 0, 0, 1, 0, 0, 0]); // One-byte parameter table, zero class attributes.
        let java8 = ClassFile::read(&bytes, JavaVersion::Java8, false).unwrap();
        assert!(matches!(
            java8.method_parameters("run", "(I)V", 1),
            Ok(None)
        ));
        let java11 = ClassFile::read(&bytes, JavaVersion::Java11, false).unwrap();
        let Err(message) = java11.method_parameters("run", "(I)V", 1) else {
            panic!("a present parameter table must agree with the JVM descriptor");
        };
        assert_eq!(
            String::from_utf16(&message).unwrap(),
            "Wrong number of parameters in MethodParameters attribute"
        );
    }
}

#[cfg(test)]
mod constant_pool_tests {
    use std::{collections::HashMap, sync::Arc};

    use super::{Constant, Pool, Reader};

    #[test]
    fn retains_modified_utf8_code_units_for_string_constants() {
        let bytes = [
            0, 3, // Two pool entries after the reserved slot.
            1, 0, 1, b'x', // ASCII text.
            1, 0, 5, 0xc0, 0x80, 0xed, 0xa0, 0x80, // NUL and an unpaired high surrogate.
        ];
        let pool = Pool::read(&mut Reader::new(&bytes)).unwrap();
        assert_eq!(pool.text(1).unwrap(), "x");
        assert_eq!(pool.entry(1).unwrap().text_units().unwrap(), [0x78]);
        assert_eq!(pool.entry(2).unwrap().text_units().unwrap(), [0, 0xd800]);
        assert!(pool.text(2).is_err());
        assert!(Pool::read(&mut Reader::new(&[0, 2, 1, 0, 1, 0])).is_err());
    }

    #[test]
    fn remaps_type_descriptors_while_preserving_string_constants() {
        assert_eq!(
            super::remap_jakarta_types("<T:Ljavax/enterprise/context/RequestScoped;>(ILjavax/ws/rs/Path;Ljava/util/List<+Ljavax/interceptor/Interceptor;>;)Ljavax/json/bind/Jsonb;".into()),
            "<T:Ljakarta/enterprise/context/RequestScoped;>(ILjakarta/ws/rs/Path;Ljava/util/List<+Ljakarta/interceptor/Interceptor;>;)Ljakarta/json/bind/Jsonb;"
        );
        assert_eq!(
            super::remap_jakarta_types(
                "(Lapp/ILjavax/servlet/Marker;IJZLjavax/json/JsonValue;)V".into()
            ),
            "(Lapp/ILjavax/servlet/Marker;IJZLjakarta/json/JsonValue;)V"
        );
        for name in [
            "javax.transaction.xa.XAResource",
            "javax.xml.parsers.DocumentBuilder",
            "javax.annotation.processing.Processor",
            "javax.net.ssl.SSLContext",
            "javax.security.auth.Subject",
            "javax.crypto.Cipher",
            "javax.sql.DataSource",
        ] {
            assert_eq!(super::jakarta_suffix(name, '.'), None, "{name}");
        }
        assert_eq!(
            super::remap_jakarta_types(
                "(Ljavax/annotation/Resource;Ljavax/annotation/processing/Processor;Ljavax/annotation/CheckForNull;)Ljavax/inject/Provider;".into()
            ),
            "(Ljakarta/annotation/Resource;Ljavax/annotation/processing/Processor;Ljavax/annotation/CheckForNull;)Ljakarta/inject/Provider;"
        );
        let descriptor = "([Ljavax/servlet/ServletRequest;Ljavax/json/JsonReader;Ljavax/xml/parsers/DocumentBuilder;Ljavax/tools/JavaCompiler;Lapp/Ljavax/servlet/Marker;)Ljavax/servlet/ServletResponse;";
        let mut pool = Pool {
            entries: vec![
                Constant::Reserved,
                Constant::AsciiText(descriptor.into()),
                Constant::String(1),
            ],
            remap_servlet: true,
            aliases: None,
            linked_names: None,
            hidden_this: None,
        };
        assert_eq!(
            pool.descriptor(1).unwrap(),
            "([Ljakarta/servlet/ServletRequest;Ljakarta/json/JsonReader;Ljavax/xml/parsers/DocumentBuilder;Ljavax/tools/JavaCompiler;Lapp/Ljavax/servlet/Marker;)Ljakarta/servlet/ServletResponse;"
        );
        assert_eq!(pool.text(1).unwrap(), descriptor);
        pool.remap_servlet = false;
        assert_eq!(pool.descriptor(1).unwrap(), descriptor);
    }

    #[test]
    fn hidden_class_replaces_only_its_this_class_entry() {
        let pool = Pool {
            entries: vec![
                Constant::Reserved,
                Constant::AsciiText("test/Body".into()),
                Constant::Class(1),
                Constant::Class(1),
                Constant::AsciiText("([Ltest/Body;)Ltest/Body;".into()),
            ],
            remap_servlet: false,
            aliases: None,
            linked_names: Some(Arc::new(HashMap::from([(
                "test/Body".into(),
                "test/Body.unjw.1".into(),
            )]))),
            hidden_this: Some((2, "test/Body.0x40000000".into())),
        };
        assert_eq!(pool.class(2).unwrap(), "test/Body.0x40000000");
        assert_eq!(pool.class(3).unwrap(), "test/Body.unjw.1");
        assert_eq!(
            pool.descriptor(4).unwrap(),
            "([Ltest/Body.unjw.1;)Ltest/Body.unjw.1;",
        );
        assert_eq!(pool.text(1).unwrap(), "test/Body");
    }
}

#[doc(hidden)]
pub fn append_write_utf(bytes: &mut Vec<u8>, text: &str) -> Result<()> {
    let offset = bytes.len();
    bytes.extend_from_slice(&[0, 0]);
    append_modified_utf8(bytes, text.encode_utf16());
    let size = u16::try_from(bytes.len() - offset - 2)
        .context("modified UTF-8 text exceeds writeUTF limit")?;
    bytes[offset..offset + 2].copy_from_slice(&size.to_be_bytes());
    Ok(())
}

#[doc(hidden)]
pub fn append_modified_utf8(bytes: &mut Vec<u8>, units: impl IntoIterator<Item = u16>) {
    for value in units {
        match value {
            1..=0x7f => bytes.push(value as u8),
            0..=0x7ff => bytes
                .extend_from_slice(&[(0xc0 | (value >> 6)) as u8, (0x80 | (value & 0x3f)) as u8]),
            _ => bytes.extend_from_slice(&[
                (0xe0 | (value >> 12)) as u8,
                (0x80 | ((value >> 6) & 0x3f)) as u8,
                (0x80 | (value & 0x3f)) as u8,
            ]),
        }
    }
}

#[doc(hidden)]
pub fn modified_utf8(bytes: &[u8]) -> Result<Vec<u16>> {
    let mut input = Reader::new(bytes);
    let mut units = Vec::with_capacity(bytes.len());
    while !input.rest.is_empty() {
        let first = input.u8()?;
        let continuation = |input: &mut Reader<'_>| {
            let byte = input.u8()?;
            ensure!(
                (0x80..=0xbf).contains(&byte),
                "invalid modified UTF-8 continuation"
            );
            Ok(u16::from(byte & 0x3f))
        };
        let unit = match first {
            1..=0x7f => u16::from(first),
            0xc0..=0xdf => {
                let unit = u16::from(first & 0x1f) << 6 | continuation(&mut input)?;
                ensure!(
                    unit >= 0x80 || unit == 0 && first == 0xc0,
                    "invalid modified UTF-8 encoding"
                );
                unit
            }
            0xe0..=0xef => {
                let unit = u16::from(first & 0xf) << 12
                    | continuation(&mut input)? << 6
                    | continuation(&mut input)?;
                ensure!(unit >= 0x800, "invalid modified UTF-8 encoding");
                unit
            }
            _ => bail!("invalid modified UTF-8 lead byte {first:#x}"),
        };
        units.push(unit);
    }
    Ok(units)
}

pub(crate) struct Reader<'a> {
    rest: &'a [u8],
    length: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            rest: bytes,
            length: bytes.len(),
        }
    }
    pub fn offset(&self) -> usize {
        self.length - self.rest.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    pub fn bytes(&mut self, length: usize) -> Result<&'a [u8]> {
        let (bytes, rest) = self
            .rest
            .split_at_checked(length)
            .ok_or_else(|| ClassFormatFailure::Truncated(self.offset()))?;
        self.rest = rest;
        Ok(bytes)
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }
    pub fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.bytes(2)?.try_into().unwrap()))
    }
    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.bytes(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_be_bytes(self.bytes(8)?.try_into().unwrap()))
    }

    pub fn finish(self) -> Result<()> {
        ensure!(
            self.is_empty(),
            "trailing classfile data at offset {}",
            self.offset()
        );
        Ok(())
    }
}
