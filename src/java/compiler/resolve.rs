//! Import scopes and type-name resolution for the Rust source compiler.

mod constructors;
mod descriptor;
mod fields;
mod generic_types;
mod hierarchy;
mod methods;
mod modules;
mod sealed;

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
};

use crate::java::classfile::{
    ABSTRACT, ANNOTATION, ENUM, FINAL, INTERFACE, PRIVATE, PROTECTED, PUBLIC, STATIC, SYNTHETIC,
};

use super::{
    Keyword, Span,
    classpath::{BinaryType, BinaryTypeId, ClassPath},
    enter::{Declarations, Source, TypeId, TypeOrigin, qualified_name},
    syntax::{self, Import, ImportKind, Modifier, TypeDeclarationKind, UnitDeclaration},
};
pub(super) use constructors::ENUM_PARAMETERS;
pub use constructors::{
    ConstructorBinding, ConstructorCall, ConstructorLookupError, EnclosingInstance,
};
pub use descriptor::DescriptorError;
pub use fields::{FieldBinding, FieldId, FieldLookupError};
use hierarchy::Hierarchy;
pub use hierarchy::{HierarchyDiagnostic, HierarchyError};
pub use methods::{
    ArgumentType, InvocationConversion, InvocationPhase, MethodBinding, MethodId, MethodLookupError,
};
pub(super) use methods::{
    FunctionalMethod, InvocationScope, InvocationTypeArgument, InvocationTypes, InvocationValue,
    PolyArgument,
};
pub(super) use methods::{WRAPPERS, method_signature};
use modules::Modules;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Class {
    Source(TypeId),
    Binary(BinaryTypeId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemberQualifier {
    Simple {
        static_context: bool,
    },
    Type(Class),
    Expression(Class),
    /// `super` or a lexically enclosing type followed by `.super`.
    Super(TypeId),
    /// A named direct superinterface followed by `.super`.
    InterfaceSuper(Class),
}

pub use MemberQualifier as FieldQualifier;
pub use MemberQualifier as MethodQualifier;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedType {
    Class(Class),
    TypeParameter { owner: TypeId, index: usize },
    EnclosingParameter { local: TypeId, index: usize },
    Primitive(Keyword),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LookupError {
    Missing,
    Inaccessible(Class),
    Ambiguous(Class, Class),
    NonStaticTypeParameter { owner: TypeId, index: usize },
}

#[derive(Debug, Eq, PartialEq)]
pub struct ImportDiagnostic {
    pub source: usize,
    pub span: Span,
    pub kind: ImportError,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ImportError {
    Type(LookupError),
    NonCanonicalType(Class),
    UnreadableModule,
    ConflictingImport { previous: Class, imported: Class },
    ConflictingDeclaration { declared: Class, imported: Class },
}

#[derive(Default)]
struct ImportScope {
    named: HashMap<String, Vec<Class>>,
    static_imports: HashMap<String, Vec<StaticImport>>,
    on_demand: Vec<OnDemand>,
    module_packages: Vec<(String, String)>,
}

struct StaticImport {
    owner: Class,
    span: Span,
}

enum OnDemand {
    Package(String),
    Members { owner: Class, static_only: bool },
}

pub struct Resolver<'a, 'tree> {
    declarations: &'a Declarations<'tree>,
    classpath: &'a ClassPath,
    modules: Modules,
    imports: Vec<ImportScope>,
    diagnostics: Vec<ImportDiagnostic>,
    hierarchy: Hierarchy,
    pub(super) completions: Option<RefCell<HashMap<Class, HashSet<Class>>>>,
    anonymous_parents: RefCell<HashMap<TypeId, (Class, Option<super::signature::Type>)>>,
    early_anonymous_classes: RefCell<HashSet<TypeId>>,
    hierarchy_diagnostics: Vec<HierarchyDiagnostic>,
    field_constants: RefCell<HashMap<FieldId, Option<super::constants::Constant>>>,
}

impl<'a, 'tree> Resolver<'a, 'tree> {
    pub(super) fn binary_type(&self, id: BinaryTypeId) -> &BinaryType {
        self.classpath.ty(id)
    }

    /// Use the same source units in the order used for declaration entry.
    pub fn new(
        sources: &[Source<'tree>],
        declarations: &'a Declarations<'tree>,
        classpath: &'a ClassPath,
    ) -> Self {
        Self::with_completions(sources, declarations, classpath, false)
    }

    pub(super) fn with_completions(
        sources: &[Source<'tree>],
        declarations: &'a Declarations<'tree>,
        classpath: &'a ClassPath,
        record: bool,
    ) -> Self {
        let mut resolver = Self {
            completions: record.then(RefCell::default),
            declarations,
            classpath,
            modules: Modules::new(sources, declarations, classpath),
            imports: Vec::with_capacity(sources.len()),
            diagnostics: Vec::new(),
            hierarchy: Hierarchy::default(),
            anonymous_parents: RefCell::default(),
            early_anonymous_classes: RefCell::default(),
            hierarchy_diagnostics: Vec::new(),
            field_constants: RefCell::default(),
        };
        for (index, source) in sources.iter().enumerate() {
            let mut scope = ImportScope::default();
            scope.on_demand.push(OnDemand::Package("java.lang".into()));
            if matches!(source.tree.declaration, UnitDeclaration::Compact { .. }) {
                scope.module_packages.extend(
                    resolver
                        .modules
                        .imports("java.base", resolver.source_module(index))
                        .unwrap_or_default(),
                );
            }
            for import in &source.tree.imports {
                if let Err(kind) = resolver.enter_import(index, import, &mut scope) {
                    resolver.diagnostics.push(ImportDiagnostic {
                        source: index,
                        span: import.span,
                        kind,
                    });
                }
            }
            resolver.imports.push(scope);
        }
        resolver.hierarchy_diagnostics = resolver.hierarchy_issues();
        resolver.check_deferred_imports(sources);
        resolver
            .diagnostics
            .sort_by_key(|diagnostic| (diagnostic.source, diagnostic.span.start));
        resolver
    }

    pub fn diagnostics(&self) -> &[ImportDiagnostic] {
        &self.diagnostics
    }

    pub fn hierarchy_diagnostics(&self) -> &[HierarchyDiagnostic] {
        &self.hierarchy_diagnostics
    }

    pub fn binary_name(&self, class: Class) -> &str {
        match class {
            Class::Source(id) => &self.declarations.ty(id).binary_name,
            Class::Binary(id) => self.classpath.binary_name(id),
        }
    }

    pub(super) fn class_from_descriptor(
        &self,
        source: usize,
        internal_name: &str,
    ) -> Option<Class> {
        self.binary_parent(self.source_module(source), &internal_name.replace('/', "."))
    }

    pub(super) fn class_referenced_from(&self, owner: Class, internal_name: &str) -> Option<Class> {
        self.binary_parent(self.module(owner), &internal_name.replace('/', "."))
    }

    pub(super) fn record_accessors(
        &self,
        class: Class,
    ) -> Result<Option<Vec<(String, String)>>, DescriptorError> {
        match class {
            Class::Binary(id) => Ok(self.classpath.ty(id).record.as_ref().map(|components| {
                components
                    .iter()
                    .map(|component| (component.name.clone(), component.descriptor.clone()))
                    .collect()
            })),
            Class::Source(id) => {
                let declaration = self.declarations.ty(id);
                let TypeOrigin::Explicit(tree) = declaration.origin else {
                    return Ok(None);
                };
                let TypeDeclarationKind::Record { components, .. } = &tree.kind else {
                    return Ok(None);
                };
                components
                    .iter()
                    .map(|component| {
                        let descriptor = self.descriptor_with_dimensions(
                            declaration.source,
                            Some(id),
                            &component.ty,
                            usize::from(component.varargs.is_some()),
                        )?;
                        Ok((component.name.text.clone(), descriptor))
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map(Some)
            }
        }
    }

    pub(super) fn testing_conversion(&self, source: usize, from: &str, to: &str) -> bool {
        if !to.starts_with(['L', '[']) || (!from.is_empty() && !from.starts_with(['L', '['])) {
            return false;
        }
        if self.assignment_conversion(source, from, to).is_some()
            || self.assignment_conversion(source, to, from).is_some()
        {
            return true;
        }
        if let (Some(from), Some(to)) = (from.strip_prefix('['), to.strip_prefix('[')) {
            return self.testing_conversion(source, from, to);
        }
        let class = |descriptor: &str| {
            descriptor
                .strip_prefix('L')
                .and_then(|name| name.strip_suffix(';'))
                .and_then(|name| self.class_from_descriptor(source, name))
        };
        if let (Some(from), Some(to)) = (class(from), class(to)) {
            return (self.is_interface_class(from) && self.access(to) & FINAL == 0)
                || (self.is_interface_class(to) && self.access(from) & FINAL == 0);
        }
        false
    }

    /// Resolve the base name of a parsed type. The arguments and dimensions
    /// remain on the syntax tree for type attribution.
    pub fn resolve_type_base(
        &self,
        source: usize,
        owner: Option<TypeId>,
        ty: &syntax::Type,
    ) -> Result<ResolvedType, LookupError> {
        self.resolve_type_syntax(source, owner, ty, false)
    }

    fn resolve_type_syntax(
        &self,
        source: usize,
        owner: Option<TypeId>,
        ty: &syntax::Type,
        in_base_clause: bool,
    ) -> Result<ResolvedType, LookupError> {
        match &ty.kind {
            syntax::TypeKind::Primitive { keyword, .. } => Ok(ResolvedType::Primitive(*keyword)),
            syntax::TypeKind::Named(segments) => {
                let path: Vec<_> = segments
                    .iter()
                    .map(|segment| segment.name.text.as_str())
                    .collect();
                self.resolve_name(source, owner, &path, in_base_clause, Some(ty.span.start))
            }
        }
    }

    /// Resolve a type name in a declaration body. The optional enclosing
    /// type supplies the immediate lexical class and type parameter scopes.
    pub fn resolve(
        &self,
        source: usize,
        owner: Option<TypeId>,
        name: &[&str],
    ) -> Result<ResolvedType, LookupError> {
        self.resolve_name(source, owner, name, false, None)
    }

    pub(super) fn resolve_at(
        &self,
        source: usize,
        owner: Option<TypeId>,
        name: &[&str],
        position: usize,
    ) -> Result<ResolvedType, LookupError> {
        self.resolve_name(source, owner, name, false, Some(position))
    }

    fn resolve_name(
        &self,
        source: usize,
        owner: Option<TypeId>,
        name: &[&str],
        in_base_clause: bool,
        position: Option<usize>,
    ) -> Result<ResolvedType, LookupError> {
        let Some((&first, rest)) = name.split_first() else {
            return Err(LookupError::Missing);
        };
        let result = match self.simple_type(source, owner, first, in_base_clause, position) {
            found @ Ok(_) if rest.is_empty() => found,
            Ok(ResolvedType::Class(class)) => {
                let class = rest.iter().try_fold(class, |qualifier, name| {
                    self.select_member(qualifier, name, source, owner, false)
                })?;
                Ok(ResolvedType::Class(class))
            }
            // An inaccessible member of a superclass does not shadow a
            // package. Keep its diagnostic if package lookup also fails.
            Err(fallback @ (LookupError::Missing | LookupError::Inaccessible(_)))
                if !rest.is_empty() =>
            {
                match self.qualified_type(source, owner, name) {
                    Err(LookupError::Missing) => Err(fallback),
                    result => result.map(ResolvedType::Class),
                }
            }
            Err(error) => Err(error),
            Ok(_) => Err(LookupError::Missing),
        };
        if let (Some(deps), Some(owner), Ok(ResolvedType::Class(target))) =
            (&self.completions, owner, &result)
            && *target != Class::Source(owner)
        {
            deps.borrow_mut().entry(Class::Source(owner)).or_default().insert(*target);
        }
        result
    }

    fn simple_type(
        &self,
        source: usize,
        owner: Option<TypeId>,
        name: &str,
        in_base_clause: bool,
        position: Option<usize>,
    ) -> Result<ResolvedType, LookupError> {
        let mut enclosing = owner;
        let mut static_context = false;
        let mut fallback = LookupError::Missing;
        while let Some(id) = enclosing {
            let class = Class::Source(id);
            let ty = self.declarations.ty(id);
            // Signature emission and erasure revisit header types after the
            // hierarchy has been linked. Members of the class, including
            // inherited ones, only enter scope inside its body.
            let in_header = matches!((ty.origin, position),
                (TypeOrigin::Explicit(tree), Some(offset))
                    if (tree.name.span.end..tree.body.span.start).contains(&offset));
            let inside = Some(id) != owner || !(in_base_clause || in_header);
            if inside
                && let Some(local) = position
                    .and_then(|position| self.declarations.local_type_at(id, name, position))
            {
                return Ok(ResolvedType::Class(Class::Source(local)));
            }
            if inside && let Some(member) = self.member(class, name) {
                return self
                    .require_access(member, source, owner)
                    .map(ResolvedType::Class);
            }
            if inside {
                match self.select_member(class, name, source, owner, false) {
                    Ok(member) => return Ok(ResolvedType::Class(member)),
                    Err(LookupError::Missing) => {}
                    Err(error @ LookupError::Inaccessible(_)) => fallback = error,
                    Err(error) => return Err(error),
                }
            }
            if let TypeOrigin::Explicit(declaration) = ty.origin
                && let Some(index) = declaration
                    .parameters
                    .iter()
                    .position(|parameter| parameter.name.text == name)
            {
                return if static_context {
                    Err(LookupError::NonStaticTypeParameter { owner: id, index })
                } else {
                    Ok(ResolvedType::TypeParameter { owner: id, index })
                };
            }
            if let Some(local) = &ty.local
                && let Some(index) = local
                    .type_parameters()
                    .iter()
                    .position(|parameter| parameter.name.text == name)
            {
                return if static_context
                    || !matches!(ty.origin, TypeOrigin::Explicit(tree)
                    if matches!(tree.kind, TypeDeclarationKind::Class { .. }))
                {
                    Err(LookupError::NonStaticTypeParameter { owner: id, index })
                } else {
                    Ok(ResolvedType::EnclosingParameter { local: id, index })
                };
            }
            static_context |= self.blocks_enclosing_instance(class);
            enclosing = ty.enclosing_type;
        }
        let imports = &self.imports[source];
        let mut named: Vec<_> = imports
            .named
            .get(name)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        for import in imports.static_imports.get(name).into_iter().flatten() {
            if let Ok(classes) = self.find_members(import.owner, name, source, None, true) {
                named.extend(classes);
            }
        }
        if !named.is_empty() {
            return self.unique(named).map(ResolvedType::Class);
        }
        let module = self.source_module(source);
        let package = self.source_package(source);
        if let Some(class) = self.top_level(module, &qualify(package, name)) {
            return Ok(ResolvedType::Class(class));
        }
        let mut candidates = Vec::new();
        for demand in &imports.on_demand {
            let candidate = match demand {
                OnDemand::Package(package) => self.in_visible_package(source, package, name)?,
                OnDemand::Members {
                    owner: target,
                    static_only,
                } => {
                    if *static_only {
                        if let Ok(classes) = self.find_members(*target, name, source, None, true) {
                            candidates.extend(classes);
                        }
                        None
                    } else {
                        self.member(*target, name)
                            .filter(|&member| self.accessible(member, source, None))
                    }
                }
            };
            candidates.extend(candidate);
        }
        if candidates.is_empty() {
            candidates.extend(
                imports
                    .module_packages
                    .iter()
                    .filter_map(|(module, package)| {
                        self.top_level(module, &qualify(package, name))
                            .filter(|&class| self.access(class) & PUBLIC != 0)
                    }),
            );
        }
        if candidates.is_empty() {
            Err(fallback)
        } else {
            self.unique(candidates).map(ResolvedType::Class)
        }
    }

    fn enter_import(
        &self,
        source: usize,
        import: &Import,
        scope: &mut ImportScope,
    ) -> Result<(), ImportError> {
        let qualified = qualified_name(&import.name);
        match import.kind {
            ImportKind::Module => {
                let packages = self
                    .modules
                    .imports(&qualified, self.source_module(source))
                    .ok_or(ImportError::UnreadableModule)?;
                scope.module_packages.extend(packages);
            }
            ImportKind::TypeOnDemand if self.visible_package(source, &qualified) => {
                scope.on_demand.push(OnDemand::Package(qualified));
            }
            ImportKind::TypeOnDemand | ImportKind::StaticOnDemand => {
                let owner = self.importable(source, &qualified)?;
                scope.on_demand.push(OnDemand::Members {
                    owner,
                    static_only: import.kind == ImportKind::StaticOnDemand,
                });
            }
            ImportKind::Type => {
                let class = self.importable(source, &qualified)?;
                self.single_import(source, &import.name.last().unwrap().text, class, scope)?;
            }
            ImportKind::Static => {
                let (owner, member) = qualified
                    .rsplit_once('.')
                    .ok_or(ImportError::Type(LookupError::Missing))?;
                let owner = self.importable(source, owner)?;
                scope
                    .static_imports
                    .entry(member.into())
                    .or_default()
                    .push(StaticImport {
                        owner,
                        span: import.span,
                    });
            }
        }
        Ok(())
    }

    fn single_import(
        &self,
        source: usize,
        name: &str,
        imported: Class,
        scope: &mut ImportScope,
    ) -> Result<(), ImportError> {
        self.check_import_declaration(source, name, imported)?;
        let types = scope.named.entry(name.into()).or_default();
        check_import_conflict(types, &[imported])
    }

    fn check_import_declaration(
        &self,
        source: usize,
        name: &str,
        imported: Class,
    ) -> Result<(), ImportError> {
        if let Some(declared) = self.declarations.sources()[source]
            .top_level_types
            .iter()
            .copied()
            .find(|&id| {
                self.declarations.ty(id).simple_name == name
                    && matches!(self.declarations.ty(id).origin, TypeOrigin::Explicit(_))
            })
            .map(Class::Source)
            .filter(|&declared| declared != imported)
        {
            return Err(ImportError::ConflictingDeclaration { declared, imported });
        }
        Ok(())
    }

    fn check_deferred_imports(&mut self, sources: &[Source<'tree>]) {
        let mut diagnostics = Vec::new();
        for (source, scope) in self.imports.iter().enumerate() {
            for (name, imports) in &scope.static_imports {
                let mut named = scope.named.get(name).cloned().unwrap_or_default();
                let mut seen = HashSet::new();
                for import in imports.iter().filter(|import| seen.insert(import.owner)) {
                    let result = match self.find_members(import.owner, name, source, None, true) {
                        Ok(classes) => classes
                            .iter()
                            .try_for_each(|&class| {
                                self.check_import_declaration(source, name, class)
                            })
                            .and_then(|()| check_import_conflict(&mut named, &classes)),
                        Err(LookupError::Missing | LookupError::Inaccessible(_))
                            if self.has_importable_field(import.owner, source, name)
                                || self.has_static_method(import.owner, source, name) =>
                        {
                            Ok(())
                        }
                        Err(error) => Err(ImportError::Type(error)),
                    };
                    if let Err(kind) = result {
                        diagnostics.push(ImportDiagnostic {
                            source,
                            span: import.span,
                            kind,
                        });
                    }
                }
            }
        }
        let mut previous = std::mem::take(&mut self.diagnostics);
        for diagnostic in &mut previous {
            if diagnostic.kind == ImportError::Type(LookupError::Missing)
                && let Some(import) = sources[diagnostic.source]
                    .tree
                    .imports
                    .iter()
                    .find(|import| import.span == diagnostic.span)
            {
                let parts: Vec<_> = import.name.iter().map(|name| name.text.as_str()).collect();
                let canonical_path = if import.kind == ImportKind::Static {
                    &parts[..parts.len().saturating_sub(1)]
                } else {
                    &parts
                };
                if let Ok(target) = self.qualified_type(diagnostic.source, None, canonical_path)
                    && !self.package(target).is_empty()
                {
                    diagnostic.kind = ImportError::NonCanonicalType(target);
                }
            }
        }
        previous.extend(diagnostics);
        self.diagnostics = previous;
    }

    fn importable(&self, source: usize, qualified: &str) -> Result<Class, ImportError> {
        let class = self
            .global_type(source, None, qualified)
            .map_err(ImportError::Type)?;
        if self.package(class).is_empty() {
            return Err(ImportError::Type(LookupError::Missing));
        }
        Ok(class)
    }

    fn global_type(
        &self,
        source: usize,
        owner: Option<TypeId>,
        qualified: &str,
    ) -> Result<Class, LookupError> {
        let mut candidates = Vec::new();
        let mut error = LookupError::Missing;
        let source_module = self.source_module(source);
        for module in self.modules.readable_from(source_module) {
            if let Some(class) = self.canonical_type(module, qualified) {
                match self.require_access(class, source, owner) {
                    Ok(class) => candidates.push(class),
                    Err(inaccessible) => error = inaccessible,
                }
            }
        }
        if candidates.is_empty() {
            Err(error)
        } else {
            self.unique(candidates)
        }
    }

    fn qualified_type(
        &self,
        source: usize,
        owner: Option<TypeId>,
        parts: &[&str],
    ) -> Result<Class, LookupError> {
        let mut candidates = Vec::new();
        let mut fallback = LookupError::Missing;
        for module in self.modules.readable_from(self.source_module(source)) {
            for boundary in 1..=parts.len() {
                let Some(top_level) = self.top_level(module, &parts[..boundary].join(".")) else {
                    continue;
                };
                let result = self
                    .require_access(top_level, source, owner)
                    .and_then(|class| {
                        parts[boundary..].iter().try_fold(class, |qualifier, name| {
                            self.select_member(qualifier, name, source, owner, false)
                        })
                    });
                match result {
                    Ok(class) => candidates.push(class),
                    Err(LookupError::Missing) => {}
                    Err(error @ LookupError::Inaccessible(_)) => fallback = error,
                    Err(error) => return Err(error),
                }
            }
        }
        if candidates.is_empty() {
            Err(fallback)
        } else {
            self.unique(candidates)
        }
    }

    fn visible_package(&self, source: usize, package: &str) -> bool {
        let from = self.source_module(source);
        self.modules.readable_from(from).iter().any(|module| {
            (module == from || self.modules.exported_to(module, package, from))
                && (self.declarations.has_package(named_module(module), package)
                    || self.classpath.has_package(module, package))
        })
    }

    fn in_visible_package(
        &self,
        source: usize,
        package: &str,
        name: &str,
    ) -> Result<Option<Class>, LookupError> {
        let qualified = qualify(package, name);
        let candidates = self
            .modules
            .readable_from(self.source_module(source))
            .iter()
            .filter_map(|module| {
                self.top_level(module, &qualified)
                    .filter(|&class| self.accessible(class, source, None))
            });
        match self.unique(candidates) {
            Ok(class) => Ok(Some(class)),
            Err(LookupError::Missing) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn is_application_fallback(&self, class: Class) -> bool {
        matches!(class, Class::Binary(id) if self.classpath.ty(id).application_fallback)
    }

    fn unique(&self, classes: impl IntoIterator<Item = Class>) -> Result<Class, LookupError> {
        let mut classes = classes.into_iter();
        let mut selected = classes.next().ok_or(LookupError::Missing)?;
        for class in classes {
            if class == selected {
                continue;
            }
            if self.binary_name(class) == self.binary_name(selected) {
                if self.is_application_fallback(class) {
                    continue;
                }
                if self.is_application_fallback(selected) {
                    selected = class;
                    continue;
                }
            }
            return Err(LookupError::Ambiguous(selected, class));
        }
        Ok(selected)
    }

    fn top_level(&self, module: &str, canonical: &str) -> Option<Class> {
        self.declarations
            .canonical_type(named_module(module), canonical)
            .filter(|&id| self.declarations.ty(id).enclosing_type.is_none())
            .map(Class::Source)
            .or_else(|| {
                self.classpath
                    .top_level(module, canonical)
                    .map(Class::Binary)
            })
    }

    fn canonical_type(&self, module: &str, name: &str) -> Option<Class> {
        for (split, _) in name.match_indices('.') {
            if let Some(owner) = self.top_level(module, &name[..split])
                && let Some(member) = name[split + 1..]
                    .split('.')
                    .try_fold(owner, |owner, name| self.member(owner, name))
            {
                return Some(member);
            }
        }
        self.top_level(module, name)
    }

    pub(super) fn member(&self, owner: Class, name: &str) -> Option<Class> {
        match owner {
            Class::Source(id) => self.declarations.member_type(id, name).map(Class::Source),
            Class::Binary(id) => self.classpath.member(id, name).map(Class::Binary),
        }
    }

    pub(super) fn enclosing(&self, class: Class) -> Option<Class> {
        match class {
            Class::Source(id) => self.declarations.ty(id).enclosing_type.map(Class::Source),
            Class::Binary(id) => {
                let ty = self.classpath.ty(id);
                self.classpath
                    .binary_type(&ty.module, ty.owner.as_deref()?)
                    .map(Class::Binary)
            }
        }
    }

    fn blocks_enclosing_instance(&self, class: Class) -> bool {
        self.access(class) & STATIC != 0
            || matches!(class, Class::Source(id)
                if self.declarations.ty(id).local.as_ref().is_some_and(|local| local.static_context))
    }

    pub(super) fn source_declaration(&self, id: TypeId) -> &super::enter::DeclaredType<'tree> {
        self.declarations.ty(id)
    }

    pub(super) fn local_types(&self, owner: TypeId) -> impl Iterator<Item = TypeId> + '_ {
        self.declarations.local_types(owner).iter().copied()
    }

    pub(super) fn anonymous_at(&self, owner: TypeId, span: Span) -> Option<TypeId> {
        self.local_types(owner).find(|&id| {
            let ty = self.declarations.ty(id);
            ty.is_anonymous() && ty.span == span
        })
    }

    pub(super) fn anonymous_parent(
        &self,
        owner: TypeId,
    ) -> Option<(Class, Option<super::signature::Type>)> {
        self.anonymous_parents
            .borrow()
            .get(&owner)
            .cloned()
            .or_else(|| {
                let ty = self.declarations.ty(owner);
                ty.is_enum_constant_class()
                    .then_some((Class::Source(ty.enclosing_type?), None))
            })
    }

    pub(super) fn bind_anonymous_parent(
        &self,
        owner: TypeId,
        class: Class,
        ty: Option<super::signature::Type>,
        early: bool,
    ) {
        if early {
            self.early_anonymous_classes.borrow_mut().insert(owner);
        }
        let previous = self
            .anonymous_parents
            .borrow_mut()
            .insert(owner, (class, ty));
        if previous.is_some_and(|(parent, _)| parent != class) {
            self.hierarchy.clear();
        }
    }

    pub(super) fn has_module(&self, name: &str) -> bool {
        self.modules.contains(name)
    }

    pub(super) fn has_compiled_package(&self, module: &str, package: &str) -> bool {
        self.classpath.contains_package_types(module, package)
    }

    pub(super) fn module_depends_on(&self, root: &str, required: &str) -> bool {
        self.modules.depends_on(root, required)
    }

    fn source_module(&self, source: usize) -> &str {
        self.declarations.sources()[source]
            .module
            .as_deref()
            .unwrap_or_default()
    }

    fn source_package(&self, source: usize) -> &str {
        self.declarations.sources()[source]
            .package
            .as_deref()
            .unwrap_or_default()
    }

    fn module(&self, class: Class) -> &str {
        match class {
            Class::Source(id) => self.source_module(self.declarations.ty(id).source),
            Class::Binary(id) => &self.classpath.ty(id).module,
        }
    }

    fn package(&self, class: Class) -> &str {
        match class {
            Class::Source(id) => self.source_package(self.declarations.ty(id).source),
            Class::Binary(id) => self
                .classpath
                .binary_name(id)
                .rsplit_once('.')
                .map_or("", |(package, _)| package),
        }
    }

    pub(super) fn same_runtime_package(&self, left: Class, right: Class) -> bool {
        self.module(left) == self.module(right) && self.package(left) == self.package(right)
    }

    pub(super) fn access(&self, class: Class) -> u16 {
        match class {
            Class::Binary(id) => self.classpath.ty(id).access,
            Class::Source(id) => {
                let ty = self.declarations.ty(id);
                let TypeOrigin::Explicit(tree) = ty.origin else {
                    return FINAL;
                };
                let mut access = modifiers(&tree.modifiers);
                if (matches!(tree.kind, TypeDeclarationKind::Enum { .. })
                    && !ty.enum_has_constant_classes())
                    || matches!(tree.kind, TypeDeclarationKind::Record { .. })
                    || ty.is_enum_constant_class()
                {
                    access |= FINAL;
                }
                if let Some(owner) = ty.enclosing_type {
                    if self.is_interface(owner) && ty.local.is_none() {
                        access |= PUBLIC | STATIC;
                    }
                    if !matches!(tree.kind, TypeDeclarationKind::Class { .. }) {
                        access |= STATIC;
                    }
                }
                access
            }
        }
    }

    pub(super) fn inner_class_access(&self, class: Class) -> u16 {
        const FLAGS: u16 = PUBLIC
            | PROTECTED
            | PRIVATE
            | STATIC
            | FINAL
            | INTERFACE
            | ABSTRACT
            | SYNTHETIC
            | ANNOTATION
            | ENUM;
        let mut access = self.access(class) & FLAGS;
        if let Class::Source(id) = class
            && let TypeOrigin::Explicit(tree) = self.declarations.ty(id).origin
        {
            access |= match tree.kind {
                TypeDeclarationKind::Interface { .. } => INTERFACE | ABSTRACT,
                TypeDeclarationKind::AnnotationInterface => INTERFACE | ABSTRACT | ANNOTATION,
                TypeDeclarationKind::Enum { .. } => ENUM,
                _ => 0,
            };
            if self.declarations.ty(id).is_enum_constant_class() {
                access |= ENUM;
            }
        }
        access
    }

    fn is_interface(&self, id: TypeId) -> bool {
        matches!(self.declarations.ty(id).origin, TypeOrigin::Explicit(tree)
            if matches!(tree.kind, TypeDeclarationKind::Interface { .. } | TypeDeclarationKind::AnnotationInterface))
    }

    pub(super) fn is_interface_class(&self, class: Class) -> bool {
        match class {
            Class::Source(id) => self.is_interface(id),
            Class::Binary(id) => self.classpath.ty(id).access & INTERFACE != 0,
        }
    }

    fn require_access(
        &self,
        class: Class,
        source: usize,
        owner: Option<TypeId>,
    ) -> Result<Class, LookupError> {
        self.accessible(class, source, owner)
            .then_some(class)
            .ok_or(LookupError::Inaccessible(class))
    }

    pub(super) fn accessible(&self, class: Class, source: usize, owner: Option<TypeId>) -> bool {
        let module = self.module(class);
        let from = self.source_module(source);
        if self.package(class).is_empty() && !self.source_package(source).is_empty() {
            return false;
        }
        if module != from && !self.modules.exported_to(module, self.package(class), from) {
            return false;
        }
        let mut enclosing = Some(class);
        while let Some(ty) = enclosing {
            if !self.member_visible(ty, source, owner) {
                return false;
            }
            enclosing = self.enclosing(ty);
        }
        true
    }

    fn member_visible(&self, class: Class, source: usize, owner: Option<TypeId>) -> bool {
        self.declaration_visible(
            self.enclosing(class).unwrap_or(class),
            self.access(class),
            source,
            owner,
            None,
        )
    }

    fn declaration_visible(
        &self,
        declaring: Class,
        access: u16,
        source: usize,
        owner: Option<TypeId>,
        protected_receiver: Option<Class>,
    ) -> bool {
        if access & PUBLIC != 0 {
            return true;
        }
        if access & PRIVATE != 0 {
            return owner.is_some_and(|owner| {
                self.outermost(Class::Source(owner)) == self.outermost(declaring)
            });
        }
        if self.module(declaring) == self.source_module(source)
            && self.package(declaring) == self.source_package(source)
        {
            return true;
        }
        if access & PROTECTED != 0 {
            let mut context = owner.map(Class::Source);
            while let Some(enclosing) = context {
                if self.is_subclass(enclosing, declaring)
                    && protected_receiver
                        .is_none_or(|receiver| self.is_subclass(receiver, enclosing))
                {
                    return true;
                }
                context = self.enclosing(enclosing);
            }
        }
        false
    }

    fn outermost(&self, mut class: Class) -> Class {
        while let Some(owner) = self.enclosing(class) {
            class = owner;
        }
        class
    }
}

fn named_module(module: &str) -> Option<&str> {
    (!module.is_empty()).then_some(module)
}

fn qualify(package: &str, name: &str) -> String {
    if package.is_empty() {
        name.into()
    } else {
        format!("{package}.{name}")
    }
}

fn modifiers(modifiers: &[Modifier]) -> u16 {
    modifiers.iter().fold(0, |flags, modifier| {
        flags
            | match modifier {
                Modifier::Keyword(Keyword::Public, _) => PUBLIC,
                Modifier::Keyword(Keyword::Protected, _) => PROTECTED,
                Modifier::Keyword(Keyword::Private, _) => PRIVATE,
                Modifier::Keyword(Keyword::Static, _) => STATIC,
                Modifier::Keyword(Keyword::Final, _) => FINAL,
                Modifier::Keyword(Keyword::Abstract, _) => ABSTRACT,
                _ => 0,
            }
    })
}

fn check_import_conflict(types: &mut Vec<Class>, imported: &[Class]) -> Result<(), ImportError> {
    let conflict = types.first().copied().and_then(|previous| {
        imported
            .iter()
            .copied()
            .find(|&imported| imported != previous)
            .map(|imported| ImportError::ConflictingImport { previous, imported })
    });
    for &class in imported {
        if !types.contains(&class) {
            types.push(class);
        }
    }
    conflict.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests;
