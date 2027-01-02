//! JSSE view of the TLS session of the final HTTP response.
use super::*;
use crate::wasm::bytecode::{
    crypto::{self, Class},
    instant::static_call,
};
use W::*;

pub(super) const SESSION: u32 = (FIELDS.len() + HTTP_FIELDS.len()) as u32 + 2;
const CERTS: &str = "()[Ljava/security/cert/Certificate;";
const STRING: &str = "()Ljava/lang/String;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Info {
    Session,
    Cipher,
    Peer,
    Local,
}

pub(super) fn methods(owner: Builtin) -> &'static [(&'static str, &'static str, Method)] {
    if owner != Builtin::LiveHttpsUrlConnection {
        return &[];
    }
    &[
        (
            "getSSLSession",
            "()Ljava/util/Optional;",
            Method::Tls(Info::Session),
        ),
        ("getCipherSuite", STRING, Method::Tls(Info::Cipher)),
        ("getServerCertificates", CERTS, Method::Tls(Info::Peer)),
        ("getLocalCertificates", CERTS, Method::Tls(Info::Local)),
    ]
}

pub(super) fn defaults<R: Read + Seek>(
    caller: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for (name, desc) in [
        (
            "getDefaultHostnameVerifier",
            "()Ljavax/net/ssl/HostnameVerifier;",
        ),
        (
            "getDefaultSSLSocketFactory",
            "()Ljavax/net/ssl/SSLSocketFactory;",
        ),
    ] {
        c.push(Call(static_call(
            caller,
            Builtin::Crypto(Class::HttpsConnection),
            name,
            desc,
            l,
        )?));
    }
    Ok(())
}

impl Info {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        field(class, SESSION, 0, c);
        c.extend([RefIsNull, If(BlockType::Empty), LocalGet(0), cast(class)]);
        native(l, c);
        crypto::session::witness(
            l.builtin_instance(Builtin::Crypto(Class::HttpSessionImpl)),
            l.builtin_instance(Builtin::Crypto(Class::SslSessionValues)),
            c,
        );
        c.extend([
            StructNewDefault(l.runtime_string()),
            ArrayNewFixed {
                array_type_index: l.classes.load("[C")?,
                array_size: 0,
            },
            Call(l.import(Import::HttpUrlSession)),
            StructSet {
                struct_type_index: class,
                field_index: SESSION,
            },
            End,
        ]);
        field(class, SESSION, 0, c);
        c.extend([RefIsNull, If(BlockType::Empty)]);
        throw(Builtin::IllegalStateException, l, c);
        c.push(End);
        field(class, SESSION, 0, c);
        let (name, desc) = match self {
            Self::Session => {
                c.push(Call(static_call(
                    class,
                    Builtin::Http(http::Class::Optional),
                    "of",
                    "(Ljava/lang/Object;)Ljava/util/Optional;",
                    l,
                )?));
                return Ok(Vec::new());
            }
            Self::Cipher => ("getCipherSuite", STRING),
            Self::Peer => ("getPeerCertificates", CERTS),
            Self::Local => ("getLocalCertificates", CERTS),
        };
        c.push(Call(virtual_call(
            Builtin::Crypto(Class::SslSession),
            name,
            desc,
            l,
        )?));
        Ok(Vec::new())
    }
}
