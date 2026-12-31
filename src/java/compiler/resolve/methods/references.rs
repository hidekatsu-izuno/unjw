use super::{
    ApplicableOverloads, ArgumentType, InvocationTypeArgument, InvocationTypes, MethodBinding,
    MethodLookupError, MethodQualifier, Resolver, STATIC, TypeId,
};

impl Resolver<'_, '_> {
    // JLS 15.13.1: an overloaded or variable arity method reference
    // cannot establish a more specific functional interface by its result.
    pub(in crate::java::compiler) fn exact_method_reference(
        &self,
        context: TypeId,
        method: &MethodBinding,
        explicit: bool,
    ) -> bool {
        let qualifier = MethodQualifier::Expression(method.qualifying_class);
        self.invocation_candidates(context, qualifier, &method.name, None)
            .is_ok_and(|(methods, _)| matches!(methods.as_slice(), [one]
                if one.method == method.method && one.access & super::VARARGS == 0
                    && (!one.generic || explicit)))
    }

    /// One arity search for a method reference. Applicable methods of the
    /// requested kind can rule out the other arity even without a winner.
    pub(in crate::java::compiler) fn reference_candidate(
        &self,
        context: TypeId,
        (qualifier, name): (MethodQualifier, &str),
        parameters: &[InvocationTypeArgument],
        types: InvocationTypes<'_>,
        static_member: bool,
    ) -> Result<(bool, Option<MethodBinding>), MethodLookupError> {
        let source = self.declarations.ty(context).source;
        let (mut candidates, static_context) =
            self.invocation_candidates(context, qualifier, name, types.receiver.map(|(_, ty)| ty))?;
        let arguments: Vec<_> = parameters
            .iter()
            .map(|p| ArgumentType::Descriptor(&p.erasure))
            .collect();
        let generics: Vec<_> = parameters.iter().map(|p| Some(&p.ty)).collect();
        let types = InvocationTypes {
            arguments: &generics,
            ..types
        };
        self.instantiate_candidates(source, &mut candidates, &arguments, &types)?;
        let Some(ApplicableOverloads {
            phase,
            candidates: applicable,
            mut conversions,
        }) = self.applicable_overloads(&candidates, source, &arguments, &generics)?
        else {
            return Ok((false, None));
        };
        let matches_kind = |index: usize| (candidates[index].access & STATIC != 0) == static_member;
        let has_match = applicable.iter().copied().any(matches_kind);
        if !has_match {
            return Ok((false, None));
        }
        let winner = match self.most_specific(
            source,
            &candidates,
            &applicable,
            arguments.len(),
            phase,
            |_, _, _| false,
        ) {
            Ok(index) if matches_kind(index) => index,
            Ok(_) | Err(MethodLookupError::Ambiguous(..)) => return Ok((true, None)),
            Err(error) => return Err(error),
        };
        let position = applicable
            .iter()
            .position(|&index| index == winner)
            .unwrap();
        let candidate = &candidates[winner];
        let refined = self.refine_for_target(source, candidate, &arguments, &types, phase)?;
        let binding = self.finish_invocation(
            (context, qualifier),
            name,
            static_context,
            (candidate, &candidates),
            (phase, conversions.swap_remove(position)),
            refined,
        )?;
        Ok((true, Some(binding)))
    }
}
