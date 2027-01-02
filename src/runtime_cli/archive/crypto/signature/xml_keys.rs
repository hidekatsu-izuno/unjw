//! Conversion between XML DSig data and the JCA host's guest handles.
use openssl::{
    bn::{BigNum, BigNumContext},
    dsa::Dsa,
    ec::{EcGroup, EcKey, EcPoint, PointConversionForm},
    nid::Nid,
    pkey::{Id, PKey, Public},
    rsa::Rsa,
    x509::{X509, X509Crl},
};
use std::sync::Arc;
use unjw_host_wasmtime::host_ref_opt;
use unjw_xml_crypto::{KeyCodec, XmlCertificate, XmlKey};
use wasmtime::{ExternRef, error::Context};

const CURVES: [(Nid, &str); 3] = [
    (Nid::X9_62_PRIME256V1, "urn:oid:1.2.840.10045.3.1.7"),
    (Nid::SECP384R1, "urn:oid:1.3.132.0.34"),
    (Nid::SECP521R1, "urn:oid:1.3.132.0.35"),
];

fn decode(bytes: &[u8]) -> Option<XmlKey> {
    let key = PKey::public_key_from_der(bytes).ok()?;
    Some(match key.id() {
        Id::RSA => {
            let rsa = key.rsa().ok()?;
            XmlKey::Rsa(rsa.n().to_vec(), rsa.e().to_vec())
        }
        Id::EC => {
            let ec = key.ec_key().ok()?;
            let curve = ec.group().curve_name()?;
            let uri = CURVES.iter().find(|(id, _)| *id == curve)?.1;
            let mut ctx = BigNumContext::new().ok()?;
            let point = ec
                .public_key()
                .to_bytes(ec.group(), PointConversionForm::UNCOMPRESSED, &mut ctx)
                .ok()?;
            XmlKey::Ec(uri, point)
        }
        Id::DSA => {
            let dsa = key.dsa().ok()?;
            XmlKey::Dsa([
                dsa.p().to_vec(),
                dsa.q().to_vec(),
                dsa.g().to_vec(),
                dsa.pub_key().to_vec(),
            ])
        }
        _ => return None,
    })
}

fn public_key(value: &XmlKey) -> Option<PKey<Public>> {
    let bn = |v: &Vec<u8>| BigNum::from_slice(v).ok();
    match value {
        XmlKey::Rsa(n, e) => PKey::from_rsa(Rsa::from_public_components(bn(n)?, bn(e)?).ok()?).ok(),
        XmlKey::Dsa([p, q, g, y]) => {
            PKey::from_dsa(Dsa::from_public_components(bn(p)?, bn(q)?, bn(g)?, bn(y)?).ok()?).ok()
        }
        XmlKey::Ec(uri, bytes) => {
            let nid = CURVES.iter().find(|(_, name)| name == uri)?.0;
            let group = EcGroup::from_curve_name(nid).ok()?;
            let mut ctx = BigNumContext::new().ok()?;
            let point = EcPoint::from_bytes(&group, bytes, &mut ctx).ok()?;
            let key = EcKey::from_public_key(&group, &point).ok()?;
            key.check_key().ok()?;
            PKey::from_ec_key(key).ok()
        }
    }
}

pub(in crate::runtime_cli::archive) fn codec<T: 'static>() -> KeyCodec<T> {
    KeyCodec {
        decode,
        validate: |key| public_key(key).is_some(),
        validate_certificate: |value| match value {
            XmlCertificate::Certificate(bytes) => X509::from_der(bytes).is_ok(),
            XmlCertificate::Crl(bytes) => X509Crl::from_der(bytes).is_ok(),
        },
        public_key: |caller, key| {
            ExternRef::new(caller, public_key(key).context("invalid XML public key")?)
        },
        certificate: |caller, value| match value {
            XmlCertificate::Certificate(bytes) => ExternRef::new(caller, X509::from_der(bytes)?),
            XmlCertificate::Crl(bytes) => {
                ExternRef::new(caller, Arc::new(X509Crl::from_der(bytes)?))
            }
        },
        from_handle: |caller, handle| {
            if let Some(cert) = host_ref_opt::<X509, _>(caller, handle)? {
                return Ok(Some(XmlCertificate::Certificate(cert.to_der()?.into())));
            }
            if let Some(crl) = host_ref_opt::<Arc<X509Crl>, _>(caller, handle)? {
                return Ok(Some(XmlCertificate::Crl(crl.to_der()?.into())));
            }
            Ok(None)
        },
    }
}
