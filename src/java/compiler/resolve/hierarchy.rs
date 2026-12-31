use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use crate::java::classfile::{FINAL, PRIVATE, PROTECTED, PUBLIC, STATIC};

use super::{
    Class, LookupError, ResolvedType, Resolver, Span, TypeId, TypeOrigin, named_module, syntax,
};
use syntax::TypeDeclarationKind;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HierarchyError {
    Unresolved(LookupError),
    ExpectedClass,
    ExpectedInterface,
    FinalSuperclass(Class),
    DuplicateSuperinterface(Class),
    CyclicInheritance,
    InvalidSealingModifiers,
    MissingPermittedSubclasses,
    InvalidPermittedSubtype(Class),
    DuplicatePermittedSubtype(Class),
    UnpermittedSubtype(Class),
    UnsealedParentRequired,
    RequiresSealingModifier,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HierarchyDiagnostic {
    pub class: TypeId,
    pub span: Span,
    pub kind: HierarchyError,
}

#[derive(Default)]
pub(super) struct Bindings {
    classes: Vec<Class>,
    diagnostics: Vec<HierarchyDiagnostic>,
}

#[derive(Default)]
pub(super) struct Hierarchy {
    cache: RefCell<Cache>,
}

#[derive(Default)]
struct Cache {
    bound: HashMap<Class, Rc<Bindings>>,
    active: HashSet<Class>,
    reentries: usize,
    owners: HashMap<Class, Rc<[(Class, bool)]>>,
    owner_count: usize,
    subclasses: HashMap<(Class, Class), bool>,
}

impl Hierarchy {
    pub(super) fn clear(&self) {
        let mut cache = self.cache.borrow_mut();
        cache.bound.clear();
        cache.owners.clear();
        cache.owner_count = 0;
        cache.subclasses.clear();
        cache.reentries += 1;
    }
}

impl Resolver<'_, '_> {
    fn lacks_anonymous_parent(&self, class: Class) -> bool {
        std::iter::successors(Some(class), |&class| self.enclosing(class)).any(|class| {
            matches!(class, Class::Source(owner) if self.declarations.ty(owner).is_anonymous()
                && self.anonymous_parent(owner).is_none())
        })
    }

    pub(super) fn supertypes(&self, class: Class) -> Rc<Bindings> {
        let start = {
            let mut cache = self.hierarchy.cache.borrow_mut();
            if let Some(result) = cache.bound.get(&class) {
                return result.clone();
            }
            if self.lacks_anonymous_parent(class) {
                return Rc::default();
            }
            if !cache.active.insert(class) {
                cache.reentries += 1;
                return Rc::default();
            }
            cache.reentries
        };
        let result = Rc::new(match class {
            Class::Source(id) => self.bind_source_parents(id),
            Class::Binary(id) => {
                let ty = self.classpath.ty(id);
                let classes = ty
                    .super_class
                    .iter()
                    .chain(&ty.interfaces)
                    .filter_map(|name| self.binary_parent(&ty.module, name))
                    .collect();
                Bindings {
                    classes,
                    diagnostics: Vec::new(),
                }
            }
        });
        if let Some(deps) = &self.completions {
            deps.borrow_mut().entry(class).or_default().extend(&result.classes);
        }
        let mut cache = self.hierarchy.cache.borrow_mut();
        cache.active.remove(&class);
        // A reentrant lookup may use an incomplete ancestor. Complete it again
        // when queried outside the dependency that caused the reentry.
        if cache.reentries == start {
            cache.bound.insert(class, result.clone());
        }
        result
    }

    pub fn direct_supertypes(&self, class: Class) -> Vec<Class> {
        self.supertypes(class).classes.clone()
    }

    fn bind_source_parents(&self, id: TypeId) -> Bindings {
        let ty = self.declarations.ty(id);
        if ty.is_anonymous() {
            let mut result = Bindings::default();
            if let Some((parent, _)) = self.anonymous_parent(id) {
                if self.is_interface_class(parent)
                    && let Some(object) =
                        self.binary_parent(self.source_module(ty.source), "java.lang.Object")
                {
                    result.classes.push(object);
                }
                result.classes.push(parent);
            }
            return result;
        }
        let (implicit, superclass, interfaces) = match ty.origin {
            TypeOrigin::Implicit { .. } => (Some("java.lang.Object"), None, &[][..]),
            TypeOrigin::Explicit(tree) => match &tree.kind {
                TypeDeclarationKind::Class {
                    superclass,
                    interfaces,
                } => (
                    superclass.is_none().then_some("java.lang.Object"),
                    superclass.as_ref(),
                    interfaces.as_slice(),
                ),
                TypeDeclarationKind::Interface { interfaces } => {
                    (None, None, interfaces.as_slice())
                }
                TypeDeclarationKind::Enum { interfaces } => {
                    (Some("java.lang.Enum"), None, interfaces.as_slice())
                }
                TypeDeclarationKind::Record { interfaces, .. } => {
                    (Some("java.lang.Record"), None, interfaces.as_slice())
                }
                TypeDeclarationKind::AnnotationInterface => {
                    (Some("java.lang.annotation.Annotation"), None, &[][..])
                }
            },
        };
        let mut result = Bindings::default();
        if let Some(name) = implicit.filter(|name| *name != ty.binary_name)
            && let Some(class) = self.binary_parent(self.source_module(ty.source), name)
        {
            result.classes.push(class);
        }
        for (interface, parent) in superclass
            .into_iter()
            .map(|parent| (false, parent))
            .chain(interfaces.iter().map(|parent| (true, parent)))
        {
            let bound = self.resolve_type_syntax(ty.source, Some(id), parent, true);
            let kind = match bound {
                Err(error) => Some(HierarchyError::Unresolved(error)),
                Ok(ResolvedType::Class(class)) if self.is_interface_class(class) == interface => {
                    if interface && result.classes.contains(&class) {
                        Some(HierarchyError::DuplicateSuperinterface(class))
                    } else {
                        result.classes.push(class);
                        (!interface && self.access(class) & FINAL != 0)
                            .then_some(HierarchyError::FinalSuperclass(class))
                    }
                }
                _ if interface => Some(HierarchyError::ExpectedInterface),
                _ => Some(HierarchyError::ExpectedClass),
            };
            if let Some(kind) = kind {
                result.diagnostics.push(HierarchyDiagnostic {
                    class: id,
                    span: parent.span,
                    kind,
                });
            }
        }
        result
    }

    pub(super) fn binary_parent(&self, from: &str, name: &str) -> Option<Class> {
        let package = name.rsplit_once('.').map_or("", |(package, _)| package);
        let mut fallback = None;
        let found = self.modules.readable_from(from).iter().find_map(|module| {
            if module != from && !self.modules.exported_to(module, package, from) {
                return None;
            }
            let class = self
                .declarations
                .binary_type(named_module(module), name)
                .map(Class::Source)
                .or_else(|| self.classpath.binary_type(module, name).map(Class::Binary))?;
            if self.is_application_fallback(class) {
                fallback = Some(class);
                None
            } else {
                Some(class)
            }
        });
        found.or(fallback)
    }

    pub(in crate::java::compiler) fn hierarchy_issues(&self) -> Vec<HierarchyDiagnostic> {
        let mut diagnostics = Vec::new();
        let mut visited = HashSet::new();
        let mut active = HashSet::new();
        for id in self.declarations.type_ids() {
            let class = Class::Source(id);
            // The receiver at the creation expression can determine the
            // superclass, as in receiver.new Inner() { ... }.
            if self.lacks_anonymous_parent(class) {
                continue;
            }
            diagnostics.extend(self.supertypes(class).diagnostics.iter().cloned());
            diagnostics.extend(self.sealing_issues(id));
            let mut pending = vec![(class, false)];
            while let Some((class, leaving)) = pending.pop() {
                if leaving {
                    active.remove(&class);
                } else if active.contains(&class) {
                    let affected = match class {
                        Class::Source(affected) => affected,
                        Class::Binary(_) => id,
                    };
                    diagnostics.push(HierarchyDiagnostic {
                        class: affected,
                        span: self.declarations.ty(affected).span,
                        kind: HierarchyError::CyclicInheritance,
                    });
                } else if visited.insert(class) {
                    active.insert(class);
                    pending.push((class, true));
                    pending.extend(self.enclosing(class).map(|owner| (owner, false)));
                    pending.extend(
                        self.supertypes(class)
                            .classes
                            .iter()
                            .rev()
                            .map(|&parent| (parent, false)),
                    );
                }
            }
        }
        diagnostics
    }

    // Preserve both paths if a diamond leaves and re-enters the qualifier's
    // package. Access, overloads and type arguments still depend on each use.
    pub(super) fn method_owners(&self, qualifier: Class) -> Rc<[(Class, bool)]> {
        let generation = {
            let cache = self.hierarchy.cache.borrow();
            if let Some(owners) = cache.owners.get(&qualifier) {
                return owners.clone();
            }
            cache.reentries
        };
        let mut pending = vec![(qualifier, true)];
        let mut visited = HashSet::new();
        let mut order = Vec::new();
        while let Some((class, local)) = pending.pop() {
            if !visited.insert((class, local)) {
                continue;
            }
            order.push((class, local));
            pending.extend(self.supertypes(class).classes.iter().rev().map(|&parent| {
                let same = local
                    && self.module(parent) == self.module(qualifier)
                    && self.package(parent) == self.package(qualifier);
                (parent, same)
            }));
        }
        let order: Rc<[_]> = order.into();
        let mut cache = self.hierarchy.cache.borrow_mut();
        // Bound retained paths even for an unusually deep inheritance chain.
        if cache.active.is_empty()
            && cache.reentries == generation
            && cache.owner_count + order.len() <= 16384
            && order
                .iter()
                .all(|(class, _)| cache.bound.contains_key(class))
        {
            cache.owner_count += order.len();
            cache.owners.insert(qualifier, order.clone());
        }
        order
    }

    #[cfg(test)]
    pub(super) fn uncached_subclass(&self, descendant: Class, target: Class) -> bool {
        let mut pending = vec![descendant];
        let mut seen = HashSet::new();
        while let Some(class) = pending.pop() {
            if class == target {
                return true;
            }
            if seen.insert(class) {
                pending.extend(self.supertypes(class).classes.iter().copied());
            }
        }
        false
    }

    pub(in crate::java::compiler) fn is_subclass(&self, descendant: Class, target: Class) -> bool {
        if descendant == target {
            return true;
        }
        let pair = (descendant, target);
        let generation = {
            let cache = self.hierarchy.cache.borrow();
            if let Some(&known) = cache.subclasses.get(&pair) {
                return known;
            }
            cache.reentries
        };
        let direct = self.supertypes(descendant);
        if direct.classes.is_empty() {
            return false;
        }
        if direct.classes.contains(&target) {
            return true;
        }
        let mut pending = direct.classes.clone();
        let mut seen = HashSet::new();
        let mut result = false;
        while let Some(class) = pending.pop() {
            if class == target {
                result = true;
                break;
            }
            if seen.insert(class) {
                pending.extend(self.supertypes(class).classes.iter().copied());
            }
        }
        let mut cache = self.hierarchy.cache.borrow_mut();
        if cache.active.is_empty()
            && cache.reentries == generation
            && cache.subclasses.len() < 4096
            && cache.bound.contains_key(&descendant)
            && seen.iter().all(|class| cache.bound.contains_key(class))
        {
            cache.subclasses.insert(pair, result);
        }
        result
    }

    pub(in crate::java::compiler) fn common_reference_erasure(
        &self,
        source: usize,
        left: &str,
        right: &str,
    ) -> String {
        const OBJECT: &str = "Ljava/lang/Object;";
        let widens = |from, to| self.assignment_conversion(source, from, to).is_some();
        if widens(left, right) {
            return right.into();
        }
        if widens(right, left) {
            return left.into();
        }
        if let (Some(left), Some(right)) = (left.strip_prefix('['), right.strip_prefix('['))
            && left.starts_with(['L', '['])
            && right.starts_with(['L', '['])
        {
            return format!("[{}", self.common_reference_erasure(source, left, right));
        }
        let class = |descriptor: &str| {
            let binary = descriptor
                .strip_prefix('L')?
                .strip_suffix(';')?
                .replace('/', ".");
            self.binary_parent(self.source_module(source), &binary)
        };
        let (Some(left), Some(right)) = (class(left), class(right)) else {
            return OBJECT.into();
        };

        let mut pending = vec![left];
        let mut seen = HashSet::new();
        let mut common = Vec::new();
        while let Some(parent) = pending.pop() {
            if seen.insert(parent) {
                if self.is_subclass(right, parent) {
                    common.push(parent);
                }
                pending.extend(self.direct_supertypes(parent));
            }
        }
        let mut minimal = common.iter().copied().filter(|&candidate| {
            !common.iter().any(|&other| {
                candidate != other
                    && (self.binary_name(candidate) == "java.lang.Object"
                        || self.is_subclass(other, candidate))
            })
        });
        let first = minimal.next();
        let representative = first.filter(|_| minimal.next().is_none()).or_else(|| {
            common
                .iter()
                .copied()
                .filter(|&class| !self.is_interface_class(class))
                .find(|&class| {
                    !common.iter().any(|&other| {
                        class != other
                            && !self.is_interface_class(other)
                            && self.is_subclass(other, class)
                    })
                })
        });
        representative.map_or_else(
            || OBJECT.into(),
            |class| format!("L{};", self.binary_name(class).replace('.', "/")),
        )
    }

    pub(in crate::java::compiler) fn select_member(
        &self,
        qualifier: Class,
        name: &str,
        source: usize,
        context: Option<TypeId>,
        static_only: bool,
    ) -> Result<Class, LookupError> {
        self.find_members(qualifier, name, source, context, static_only)
            .and_then(|classes| self.unique(classes))
    }

    pub(super) fn find_members(
        &self,
        qualifier: Class,
        name: &str,
        source: usize,
        context: Option<TypeId>,
        static_only: bool,
    ) -> Result<Vec<Class>, LookupError> {
        let mut accessible = Vec::new();
        let mut fallback = LookupError::Missing;
        self.visit_named_members(
            qualifier,
            |class| self.member(class, name),
            |class, member, package_chain| {
                let access = self.access(member);
                if !static_only || access & STATIC != 0 {
                    if can_inherit(qualifier, class, access, package_chain)
                        && self.member_visible(member, source, context)
                    {
                        if !accessible.contains(&member) {
                            accessible.push(member);
                        }
                    } else {
                        fallback = LookupError::Inaccessible(member);
                    }
                }
            },
        );
        if accessible.is_empty() {
            Err(fallback)
        } else {
            Ok(accessible)
        }
    }

    pub(super) fn visit_named_members<T, I: IntoIterator<Item = T>>(
        &self,
        qualifier: Class,
        mut declared: impl FnMut(Class) -> I,
        mut visit: impl FnMut(Class, T, bool),
    ) {
        let qualifier_module = self.module(qualifier);
        let qualifier_package = self.package(qualifier);
        let mut seen = HashSet::new();
        let mut pending = vec![(qualifier, true)];
        while let Some((class, package_chain)) = pending.pop() {
            if !seen.insert((class, package_chain)) {
                continue;
            }
            let mut members = declared(class).into_iter().peekable();
            if members.peek().is_some() {
                for member in members {
                    visit(class, member, package_chain);
                }
            } else {
                pending.extend(self.supertypes(class).classes.iter().rev().map(|&parent| {
                    let same_package = self.module(parent) == qualifier_module
                        && self.package(parent) == qualifier_package;
                    (parent, package_chain && same_package)
                }));
            }
        }
    }
}

pub(super) fn can_inherit(
    qualifier: Class,
    declaring: Class,
    access: u16,
    package_chain: bool,
) -> bool {
    qualifier == declaring
        || access & PRIVATE == 0 && (access & (PUBLIC | PROTECTED) != 0 || package_chain)
}
