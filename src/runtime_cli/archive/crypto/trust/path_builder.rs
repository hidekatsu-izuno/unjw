//! Candidate certification paths discovered through the platform trust engine.

use crate::runtime_cli::MutexExt;
use openssl::{
    stack::Stack,
    x509::{
        X509, X509StoreContext,
        store::X509StoreBuilder,
        verify::{X509VerifyFlags, X509VerifyParam},
    },
};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, Linker, Result, Val};

use super::{GuestArray, Handle, Import, abi, certificates, state};
use openssl::x509::X509VerifyResult;
use std::sync::{Arc, Mutex};
use wasmtime::ExternRef;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>, runtime: fn(&mut T) -> &mut crate::runtime_cli::archive::Runtime) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathSearch.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(&mut caller, Arc::new(Mutex::new(Search::default())))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CertificatePathNext.name(),
        move |mut caller: Caller<'_, T>,
         targets: GuestArray,
         candidates: GuestArray,
         anchors: GuestArray,
         target_index: i32,
         depth: i32,
         time: i64,
         template: GuestArray,
         search: Option<Handle>| {
            let rules = super::restrictions(runtime(caller.data_mut()));
            find(
                &mut caller,
                rules.as_deref(),
                targets,
                candidates,
                anchors,
                target_index,
                depth,
                time,
                template,
                search,
            )
        },
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn find<T>(
    caller: &mut Caller<'_, T>,
    rules: Option<&super::tls::policy::Rules>,
    targets: GuestArray,
    candidates: GuestArray,
    anchors: GuestArray,
    target_index: i32,
    depth: i32,
    time: i64,
    template: GuestArray,
    search: Option<Handle>,
) -> Result<Option<GuestArray>> {
    let Some(targets) = certificates(caller, &targets)? else {
        return Ok(None);
    };
    let Some(candidates) = certificates(caller, &candidates)? else {
        return Ok(None);
    };
    let Some(anchors) = certificates(caller, &anchors)? else {
        return Ok(None);
    };
    let Some(target) = targets.get(target_index as usize) else {
        return Ok(None);
    };
    // Keep the candidate indices stable for the guest. When the preferred
    // path violates policy, continue the existing bounded alternative search.
    let next = |cursor: &mut Search| -> Result<Option<Vec<i32>>> {
        let millis = if time == i64::MIN { jiff::Timestamp::now().as_millisecond() } else { time };
        loop {
            let Some(path) = cursor.next(target, &candidates, &anchors, depth, time)? else {
                return Ok(None);
            };
            let allowed = rules.is_none_or(|rules| path.iter().skip(1).all(|&i| {
                let cert = if i < 0 { target } else { &candidates[i as usize] };
                rules.certificates.permits(cert, millis, super::tls::certificates::Usage::Generic, false)
            }));
            if allowed {
                return Ok(Some(path));
            }
        }
    };
    let result = if let Some(handle) = search {
        // A JSSE builder pins the peer leaf, which may also occur in the stores.
        if target_index != 0 {
            return Ok(None);
        }
        let search = state::<Search, _>(caller, &handle)?;
        let mut search = search.lock_unpoisoned();
        next(&mut search)?
    } else if rules.is_some() {
        next(&mut Search::default())?
    } else {
        build(target, &candidates, &anchors, depth, time)?
    };
    let Some(path) = result else {
        return Ok(None);
    };
    let ty = template.ty(&*caller)?;
    let array = ArrayRefPre::new(&mut *caller, ty);
    let values: Vec<_> = path.into_iter().map(Val::I32).collect();
    ArrayRef::new_fixed(caller, &array, &values).map(Some)
}

// One cursor per JSSE validation. Keep the platform's preferred path first,
// then walk issuer alternatives lazily if the Java policy rejects it.
#[derive(Default)]
struct Search {
    first: Option<Vec<i32>>,
    positions: Vec<usize>,
    chain: Vec<usize>,
    remaining: usize,
}

impl Search {
    fn next(
        &mut self,
        target: &X509,
        candidates: &[X509],
        anchors: &[X509],
        depth: i32,
        time: i64,
    ) -> Result<Option<Vec<i32>>> {
        if self.positions.is_empty() {
            self.first = build(target, candidates, anchors, depth, time)?;
            self.positions.push(0);
            // Bound work on cyclic or densely cross-signed untrusted inputs.
            self.remaining = 100_000;
            if self.first.is_some() {
                return Ok(self.first.clone());
            }
        }
        // A custom CertStore may return different contents on a later call.
        if self.chain.iter().any(|&i| i >= candidates.len()) {
            return Ok(None);
        }
        while let Some(position) = self.positions.last_mut() {
            if self.remaining == 0 {
                break;
            }
            self.remaining -= 1;
            let index = *position;
            *position += 1;
            let subject = self.chain.last().map_or(target, |&i| &candidates[i]);
            if let Some(anchor) = anchors.get(index) {
                if anchor != subject && anchor.issued(subject) != X509VerifyResult::OK {
                    continue;
                }
                let issuers: Vec<_> = self.chain.iter().map(|&i| candidates[i].clone()).collect();
                // Issuer matching only guides the search. Verify every path from
                // scratch with the requested time, depth and a real trust anchor.
                let Some(mut path) =
                    build(target, &issuers, std::slice::from_ref(anchor), depth, time)?
                else {
                    continue;
                };
                path[0] = i32::try_from(index)?;
                for entry in path.iter_mut().skip(2) {
                    *entry = i32::try_from(self.chain[*entry as usize])?;
                }
                if Some(&path) != self.first.as_ref() && path.len() == self.chain.len() + 2 {
                    return Ok(Some(path));
                }
            } else if let Some(issuer) = candidates.get(index - anchors.len()) {
                if issuer == target
                    || self.chain.iter().any(|&i| &candidates[i] == issuer)
                    || issuer.issued(subject) != X509VerifyResult::OK
                {
                    continue;
                }
                self.chain.push(index - anchors.len());
                self.positions.push(0);
            } else {
                self.positions.pop();
                self.chain.pop();
            }
        }
        Ok(None)
    }
}

#[cfg(any(windows, target_os = "macos"))]
fn build(
    target: &X509,
    candidates: &[X509],
    anchors: &[X509],
    depth: i32,
    time: i64,
) -> Result<Option<Vec<i32>>> {
    if anchors.is_empty() { return Ok(None); }
    let input = std::iter::once(target).chain(candidates)
        .map(|cert| cert.to_der()).collect::<std::result::Result<Vec<_>,_>>()?;
    let roots = anchors.iter().map(|cert| cert.to_der())
        .collect::<std::result::Result<Vec<_>,_>>()?;
    let when = (time != i64::MIN).then(|| time.div_euclid(1000));
    Ok(super::tls::platform::build_path(&input, &roots, depth, when))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn build(
    target: &X509,
    candidates: &[X509],
    anchors: &[X509],
    depth: i32,
    time: i64,
) -> Result<Option<Vec<i32>>> {
    if anchors.is_empty() {
        return Ok(None);
    }
    let mut params = X509VerifyParam::new()?;
    params.set_flags(X509VerifyFlags::PARTIAL_CHAIN | X509VerifyFlags::TRUSTED_FIRST)?;
    if depth >= 0 {
        params.set_depth(depth);
    }
    if time != i64::MIN {
        params.set_time(time.div_euclid(1000).try_into()?);
    }
    let mut store = X509StoreBuilder::new()?;
    store.set_param(&params)?;
    let mut added = Vec::new();
    for cert in anchors {
        if !added.contains(&cert) {
            store.add_cert(cert.clone())?;
            added.push(cert);
        }
    }
    let store = store.build();
    let mut untrusted = Stack::new()?;
    for cert in candidates {
        if cert != target {
            untrusted.push(cert.clone())?;
        }
    }
    let mut context = X509StoreContext::new()?;
    let path = context.init(&store, target, &untrusted, |context| {
        if !context.verify_cert()? {
            return Ok(None);
        }
        Ok(context
            .chain()
            .map(|chain| chain.iter().map(|cert| cert.to_owned()).collect::<Vec<_>>()))
    })?;
    let Some(path) = path else { return Ok(None) };
    path_indices(&path, target, candidates, anchors)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn path_indices(
    path: &[X509],
    target: &X509,
    candidates: &[X509],
    anchors: &[X509],
) -> Result<Option<Vec<i32>>> {
    let Some((anchor, chain)) = path.split_last() else {
        return Ok(None);
    };
    let Some(anchor) = anchors.iter().position(|cert| cert == anchor) else {
        return Ok(None);
    };
    let mut indices = vec![i32::try_from(anchor)?];
    for (depth, cert) in chain.iter().enumerate() {
        if depth == 0 && cert == target {
            indices.push(-1);
        } else if let Some(index) = candidates.iter().position(|present| present == cert) {
            indices.push(i32::try_from(index)?);
        } else {
            return Ok(None);
        }
    }
    Ok(Some(indices))
}
