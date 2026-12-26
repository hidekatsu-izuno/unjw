//! Authenticate archive members before they are compiled or embedded.

use super::*;
use crate::java::jar_signing::Plan;
use crate::java::jar_signing::Signer;

impl<R: Read + Seek> BinaryArchive<R> {
    fn signing_archive(&self, library: Option<usize>) -> Option<usize> {
        library.filter(|&i| !matches!(self.dependencies[i], Dependency::Prefix))
    }

    /// Signers listed in the authenticated manifest for a successfully read entry.
    pub(crate) fn entry_signer_chains(&self, unit: usize, entry: usize) -> Option<&[Signer]> {
        let unit = &self.units[unit];
        let plan = self
            .signing
            .get(&self.signing_archive(unit.library))?
            .as_ref()?;
        let name = &unit.entries[entry].archive_name;
        Some(&plan.entry(name)?.signers)
    }

    pub(super) fn verify_entry(&mut self, unit: usize, entry: usize, bytes: &[u8]) -> Result<()> {
        let library = self.signing_archive(self.units[unit].library);
        self.load_signatures(library)?;
        let name = &self.units[unit].entries[entry].archive_name;
        self.verify_signature(library, name, bytes)
    }

    pub(super) fn verify_member(
        &mut self,
        library: Option<usize>,
        name: &str,
        bytes: &[u8],
    ) -> Result<()> {
        let library = self.signing_archive(library);
        self.load_signatures(library)?;
        self.verify_signature(library, name, bytes)
    }

    fn verify_signature(&self, library: Option<usize>, name: &str, bytes: &[u8]) -> Result<()> {
        verify_member_bytes(
            self.signing.get(&library).and_then(Option::as_ref),
            name,
            bytes,
        )
    }

    pub(super) fn load_signatures(&mut self, library: Option<usize>) -> Result<()> {
        if self.signing.contains_key(&library) {
            return Ok(());
        }
        let release = self.release;
        let plan = match library {
            None => self
                .root
                .as_mut()
                .map(|root| Plan::load(root, release))
                .transpose(),
            Some(index) => match self.dependencies.get_mut(index) {
                Some(Dependency::Jar(jar)) => Plan::load(jar, release).map(Some),
                Some(Dependency::ExternalPrefix { archive, .. }) => {
                    Plan::load(archive, release).map(Some)
                }
                _ => Ok(None),
            },
        }
        .map_err(|error| {
            anyhow::anyhow!("JAR signature metadata verification failed: {error:?}")
        })?;
        self.signing.insert(library, plan);
        Ok(())
    }
}

pub(super) fn verify_member_bytes(plan: Option<&Plan>, name: &str, bytes: &[u8]) -> Result<()> {
    if let Some(plan) = plan {
        plan.verify(name, bytes).map_err(|error| {
            anyhow::anyhow!("JAR signature verification failed for {name}: {error:?}",)
        })?;
    }
    Ok(())
}
