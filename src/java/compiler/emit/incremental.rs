//! Reuse whole source files only when all declarations are unchanged.
use super::*;

#[derive(Default)]
pub struct Incremental {
    pub declarations: Vec<[u8; 32]>,
    pub reuse: Vec<bool>,
}

impl Incremental {
    pub(super) fn select(
        &mut self,
        sources: &[Source<'_>],
        files: &[SourceFile<'_>],
    ) -> Result<&[bool]> {
        // Implicit source discovery can append units after an initial pass.
        if sources.len() != files.len() {
            self.declarations.clear();
            self.reuse.clear();
            return Ok(&[]);
        }
        let mut declarations = Vec::with_capacity(files.len());
        for (source, file) in sources.iter().zip(files) {
            let mut bytes = Vec::new();
            let mut start = 0;
            // Keep the exact text outside method and constructor bodies, including
            // field initializers (inlined constants), annotations and imports.
            if let UnitDeclaration::Ordinary { types, .. } = &source.tree.declaration {
                for ty in types {
                    let Some(members) = &ty.body.members else {
                        continue;
                    };
                    for member in &members.declarations {
                        let body = match &member.kind {
                            MemberKind::Method(method) => method.body.as_ref(),
                            MemberKind::Constructor(ctor) => Some(&ctor.body),
                            _ => None,
                        };
                        if let Some(body) = body {
                            let span = body.get(body.root).span;
                            append(&mut bytes, &file.text[start..span.start]);
                            start = span.end;
                        }
                    }
                }
            }
            append(&mut bytes, &file.text[start..]);
            declarations.push(unjw_crypto::sha256(&bytes)?);
        }
        if self.declarations != declarations || self.reuse.len() != files.len() {
            self.reuse = vec![false; files.len()];
        }
        self.declarations = declarations;
        Ok(&self.reuse)
    }
}

fn append(bytes: &mut Vec<u8>, text: &[u16]) {
    bytes.extend_from_slice(&text.len().to_le_bytes());
    bytes.extend(text.iter().flat_map(|unit| unit.to_le_bytes()));
}
