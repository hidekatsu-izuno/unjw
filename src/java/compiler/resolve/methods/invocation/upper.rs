//! Upper bounds contributed by contravariant method arguments.
use super::{InvocationScope, Resolver, Type};

impl Resolver<'_, '_> {
    // With no lower bounds, infer the greatest lower bound of the known
    // upper bounds. A caller's type variable must retain its identity: an
    // intersection T & I can be assigned to T as well as to I.
    pub(super) fn resolve_upper_bounds(
        &self,
        source: usize,
        inferred: &[Type],
        declared: &[Type],
        scope: Option<InvocationScope<'_>>,
    ) -> anyhow::Result<Option<Type>> {
        let mut bounds = Vec::new();
        let concrete = declared.iter().filter(|ty| !ty.uses_type_variables());
        'next: for limit in inferred.iter().chain(concrete) {
            let mut index = 0;
            while index < bounds.len() {
                if self.generic_bound(source, &bounds[index], limit)? {
                    continue 'next;
                }
                if self.generic_bound(source, limit, &bounds[index])? {
                    bounds.remove(index);
                } else {
                    index += 1;
                }
            }
            bounds.push(limit.clone());
        }
        if bounds.len() <= 1 {
            return Ok(bounds.pop());
        }

        // Validate the erasures as well. Two unrelated classes, or a final
        // class and an interface it does not implement, cannot intersect.
        let mut erasures = Vec::<String>::new();
        for bound in &bounds {
            let Some(erased) = self.invocation_erasure(bound, &[], scope)? else {
                return Ok(None);
            };
            for previous in &erasures {
                if !self.testing_conversion(source, previous, &erased) {
                    return Ok(None);
                }
            }
            erasures.push(erased);
        }
        // The class bound, when present, supplies the verifier type.
        // Type variables remain in the intersection for generic checking.
        bounds.sort_by_key(|ty| match ty {
            Type::Class { name, .. } if self.class_from_descriptor(source, name)
                .is_some_and(|class| !self.is_interface_class(class)) => 0,
            Type::Variable(_) => 2,
            _ => 1,
        });
        if let Some(scope) = scope {
            let named = bounds.iter().filter(|ty| matches!(ty, Type::Class { .. }))
                .cloned().collect::<Vec<_>>();
            if named.len() > 1 && self.validate_intersection(scope.owner, &named).is_err() {
                return Ok(None);
            }
        }
        Ok(Some(Type::Intersection(bounds)))
    }
}
