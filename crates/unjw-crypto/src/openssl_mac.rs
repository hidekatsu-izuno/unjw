use super::{jca, status};
use openssl::{
    error::ErrorStack,
    hash::MessageDigest,
    md::{Md, MdRef},
    md_ctx::MdCtx,
    pkey::{PKey, Private},
};

pub(super) struct Mac(&'static MdRef, Option<Hmac>);

struct Hmac {
    key: PKey<Private>,
    context: MdCtx,
}

impl Mac {
    pub fn open(name: &str) -> Option<(i32, Self)> {
        let md = Md::from_nid(MessageDigest::from_name(name)?.type_())?;
        Hmac::new(md, PKey::hmac(&[0]).ok()?).ok()?;
        Some((md.size() as i32, Self(md, None)))
    }

    pub fn init(&mut self, key: &[u8]) -> i32 {
        let Self(md, state) = self;
        match PKey::hmac(key).and_then(|key| Hmac::new(md, key)) {
            Ok(mac) => {
                *state = Some(mac);
                jca::OK
            }
            Err(_) => jca::INVALID_KEY,
        }
    }

    pub fn update(&mut self, input: &[u8]) -> i32 {
        match self {
            Self(_, Some(mac)) => status(mac.context.digest_sign_update(input)),
            Self(_, None) => jca::UNINITIALIZED,
        }
    }

    pub fn finish(&mut self) -> (i32, Option<Vec<u8>>) {
        let result = match self {
            Self(md, Some(mac)) => mac.finish(md),
            Self(_, None) => return (jca::UNINITIALIZED, None),
        };
        match result {
            Ok(data) => (jca::OK, Some(data)),
            Err(_) => (jca::FAILED, None),
        }
    }

    pub fn reset(&mut self) -> i32 {
        match self {
            Self(md, Some(mac)) => status(mac.reset(md)),
            Self(_, None) => jca::OK,
        }
    }
}

impl Hmac {
    fn new(md: &MdRef, key: PKey<Private>) -> std::result::Result<Self, ErrorStack> {
        let mut context = MdCtx::new()?;
        context.digest_sign_init(Some(md), &key)?;
        Ok(Self { key, context })
    }

    pub fn finish(&mut self, md: &MdRef) -> std::result::Result<Vec<u8>, ErrorStack> {
        let mut output = Vec::with_capacity(md.size());
        self.context.digest_sign_final_to_vec(&mut output)?;
        self.reset(md)?;
        Ok(output)
    }

    pub fn reset(&mut self, md: &MdRef) -> std::result::Result<(), ErrorStack> {
        *self = Self::new(md, self.key.clone())?;
        Ok(())
    }
}
