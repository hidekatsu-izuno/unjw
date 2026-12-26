//! Startup provider configuration. Only linked providers can be installed.
//! The guest copies the order once, then manages additions and removals.
use super::{Caller, Import, Linker, Result, Runtime, Settings, abi};
use abi::crypto::provider_order as order;

const PREFIX: &str = "security.provider.";
const BUILTINS: [(&str, &str, i32); 5] = [
    ("SUN", "sun.security.provider.Sun", order::SUN),
    ("SunRsaSign", "sun.security.rsa.SunRsaSign", order::RSA),
    ("SunEC", "sun.security.ec.SunEC", order::EC),
    (
        "SunJSSE",
        "com.sun.net.ssl.internal.ssl.Provider",
        order::JSSE,
    ),
    ("SunJCE", "com.sun.crypto.provider.SunJCE", order::JCE),
];

pub(super) fn defaults(settings: &mut Settings, release: i32) {
    for (index, (name, class, _)) in BUILTINS.into_iter().enumerate() {
        let value = if release == 8 { class } else { name };
        settings.values.insert(
            format!("{PREFIX}{}", index + 1).encode_utf16().collect(),
            value.encode_utf16().collect(),
        );
    }
}

fn positions(settings: &Settings, release: i32) -> i32 {
    let mut slots = 0;
    let mut count = 0;
    for number in 1.. {
        let Some(raw) = settings.values.get(
            &format!("{PREFIX}{number}")
                .encode_utf16()
                .collect::<Vec<_>>(),
        ) else {
            break;
        };
        let value = String::from_utf16_lossy(raw);
        let value = value.trim_matches(|c| c <= ' ');
        if value.is_empty() {
            break;
        }
        let Some((_, _, shift)) = BUILTINS
            .into_iter()
            .find(|&(name, class, _)| value == class || (release >= 11 && value == name))
        else {
            continue;
        };
        if (slots >> shift) & order::MASK == 0 {
            count += 1;
            slots |= count << shift;
        }
    }
    slots | count
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityProviderOrder.name(),
        move |mut caller: Caller<'_, T>, release: i32| {
            let state = runtime(caller.data_mut());
            let settings = state
                .security_settings
                .get_or_init(|| Settings::load(state, release));
            (settings.error, positions(settings, release))
        },
    )?;
    Ok(())
}
