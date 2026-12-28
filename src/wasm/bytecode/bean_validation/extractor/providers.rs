//! Index service declarations at link time. Only the factory creates
//! application instances, shared by validators from that factory.
use super::*;
use crate::java::classfile::{
    ClassFile, TypeAnnotationTarget as Target, TypePathStep as Step,
    signatures::{self, Argument, Type},
};

pub(in crate::wasm::bytecode::bean_validation) const SERVICE: &str =
    "jakarta/validation/valueextraction/ValueExtractor";
const MARKER: &str = "Ljakarta/validation/valueextraction/ExtractedValue;";

pub(in crate::wasm::bytecode::bean_validation) struct Provider {
    pub(super) container: String,
    pub(super) argument: Option<u8>,
    pub(super) extracted: String,
    pub(super) unwrap: bool,
    pub(super) automatic: Vec<String>,
    pub(in crate::wasm::bytecode::bean_validation) implementation: String,
    pub(in crate::wasm::bytecode::bean_validation) alternates: Vec<String>,
}

pub(super) fn declaration(file: &ClassFile) -> Result<Option<Provider>> {
    let Some(signature) = file.signature.as_deref().and_then(signatures::class) else {
        return Ok(None);
    };
    let Some(position) = file.interfaces.iter().position(|name| name == SERVICE) else {
        return Ok(None);
    };
    let Some(Type::Class { arguments, .. }) = signature.parents.get(position + 1) else {
        return Ok(None);
    };
    let [
        Argument::Exact(Type::Class {
            name, arguments, ..
        }),
    ] = arguments.as_slice()
    else {
        return Ok(None);
    };
    if !arguments.iter().all(|arg| matches!(arg, Argument::Any)) {
        return Ok(None);
    }
    let mut extraction = None;
    for marker in file.type_annotations(file.visible_type_annotations.as_deref())? {
        if marker.target != Target::Supertype(position as u16)
            || marker.annotation.descriptor != MARKER
        {
            continue;
        }
        if extraction.is_some() {
            return Ok(None);
        }
        let ty = match marker.annotation.elements.get("type") {
            Some(crate::java::classfile::AnnotationValue::Class(ty)) if ty != "V" => Some(ty),
            _ => None,
        };
        extraction = Some(match (marker.path.as_slice(), ty) {
            ([Step::Argument(0), Step::Argument(n)], None) if (*n as usize) < arguments.len() => {
                (Some(*n), "Ljava/lang/Object;".to_owned())
            }
            ([Step::Argument(0)], Some(ty)) if arguments.is_empty() => (None, ty.clone()),
            _ => return Ok(None),
        });
    }
    let unwrap = unwrap_by_default(file)?;
    Ok(extraction.map(|(argument, extracted)| Provider {
        container: name.clone(),
        argument,
        extracted,
        unwrap,
        automatic: Vec::new(),
        implementation: file.name.clone(),
        alternates: Vec::new(),
    }))
}

pub(super) fn unwrap_by_default(file: &ClassFile) -> Result<bool> {
    Ok(!file
        .runtime_annotations(|d| d == "Ljakarta/validation/valueextraction/UnwrapByDefault;")?
        .is_empty())
}

// The annotated interface can be several edges above the registered class.
// Walk only registered providers, without loading unrelated WAR classes.
fn registered_declaration<R: Read + Seek>(
    l: &mut Linker<R>,
    file: &ClassFile,
) -> Result<Option<Provider>> {
    if file.interfaces.iter().any(|i| i == SERVICE) {
        return declaration(file);
    }
    let parents = |f: &ClassFile| {
        f.super_class
            .iter()
            .chain(&f.interfaces)
            .cloned()
            .collect::<Vec<_>>()
    };
    let mut pending = parents(file);
    let mut seen = std::collections::HashSet::new();
    let mut found = None;
    while let Some(name) = pending.pop() {
        if name == "java/lang/Object" || !seen.insert(name.clone()) {
            continue;
        }
        let Some(parent) = l.classes.bean_file(&name) else {
            continue;
        };
        if parent.interfaces.iter().any(|i| i == SERVICE) {
            let Some(mut provider) = declaration(&parent)? else {
                return Ok(None);
            };
            if found.is_some() {
                return Ok(None);
            }
            provider.implementation = file.name.clone();
            provider.unwrap = unwrap_by_default(file)?;
            found = Some(provider);
        } else {
            pending.extend(parents(&parent));
        }
    }
    Ok(found)
}

// XML may name a subclass while the catalogue indexes the declaration
// on its parent. Match the extracted type argument as well as the container.
pub(in crate::wasm::bytecode::bean_validation) fn xml_slot<R: Read + Seek>(
    l: &mut Linker<R>,
    catalogue: &Extractors,
    name: &str,
) -> Result<Option<usize>> {
    let Some(file) = l.classes.bean_file(name) else {
        return Ok(None);
    };
    let Some(xml) = registered_declaration(l, &file)? else {
        return Ok(None);
    };
    Ok(catalogue
        .providers
        .iter()
        .position(|p| p.container == xml.container && p.argument == xml.argument))
}

pub(in crate::wasm::bytecode::bean_validation) fn read<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<std::result::Result<Vec<Provider>, Class>> {
    if !l.classes.declares_named_service(SERVICE) {
        return Ok(Ok(Vec::new()));
    }
    let mut names = Vec::new();
    for module in l.classes.archive_modules().values() {
        for (service, providers) in &module.provides {
            if service == SERVICE {
                names.extend(providers.iter().cloned());
            }
        }
    }
    let path: Vec<_> = format!("META-INF/services/{}", SERVICE.replace('/', "."))
        .encode_utf16()
        .collect();
    if let Some(entries) = l.classes.resource_names().get(&path) {
        for &entry in &entries.entries {
            let bytes = l.classes.read_resource(entry)?.0;
            for line in String::from_utf8_lossy(&bytes).lines() {
                let name = line.split('#').next().unwrap_or_default().trim();
                if !name.is_empty() {
                    names.push(name.replace('.', "/"));
                }
            }
        }
    }
    let mut result: Vec<Provider> = Vec::new();
    for name in names {
        if result.iter().any(|p| p.implementation == name) {
            continue;
        }
        let Some(file) = l.classes.bean_file(&name) else {
            return Ok(Err(ValidationException));
        };
        let Some(provider) = registered_declaration(l, &file)? else {
            return Ok(Err(ExtractorDefinition));
        };
        if result
            .iter()
            .any(|p| p.container == provider.container && p.argument == provider.argument)
        {
            return Ok(Err(ExtractorDeclaration));
        }
        result.push(provider);
    }
    Ok(Ok(result))
}

pub(in crate::wasm::bytecode::bean_validation) fn create<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let providers = match read(l)? {
        Ok(v) if v.is_empty() => {
            c.push(W::RefNull(NULL_REF));
            return Ok(());
        }
        Ok(v) => v,
        Err(kind) => {
            throw(B(kind), l, c);
            return Ok(());
        }
    };
    for provider in &providers {
        let name = &provider.implementation;
        let owner = l.classes.load(name)?;
        let ty = l.allocate(owner, name)?;
        let constructor = crate::java::classfile::MethodRef {
            class: name.clone(),
            name: "<init>".into(),
            descriptor: "()V".into(),
        };
        let Some(init) = l.construct(owner, &constructor, ty, ty)? else {
            throw(ERROR, l, c);
            return Ok(());
        };
        c.extend([
            W::Call(l.initialize(ty)),
            l.new_object(ty),
            W::LocalTee(0),
            W::Call(init),
            W::LocalGet(0),
        ]);
    }
    c.push(W::ArrayNewFixed {
        array_type_index: l.classes.load("[Ljava/lang/Object;")?,
        array_size: providers.len() as u32,
    });
    Ok(())
}
