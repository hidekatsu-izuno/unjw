pub const CANONICAL_BYTES: i32 = 100;
pub const DIGEST_BYTES: i32 = 101;

pub const OK: i32 = 0;
pub const UNSUPPORTED: i32 = 1;
pub const INVALID: i32 = 2;
pub const FAILED: i32 = 3;

pub const SIGNATURE_ALGORITHM: i32 = 0;
pub const CANONICAL_ALGORITHM: i32 = 1;
pub const TRANSFORM_ALGORITHM: i32 = 2;

pub const ID: i32 = 0;
pub const URI: i32 = 1;
pub const TYPE: i32 = 2;
pub const SIGNATURE_VALUE_ID: i32 = 3;
pub const CANONICAL_URI: i32 = 4;
pub const SIGNATURE_URI: i32 = 5;
pub const DIGEST_URI: i32 = 6;

pub const REFERENCES: i32 = 0;
pub const TRANSFORMS: i32 = 1;
pub const SIGNED_INFO: i32 = 2;
pub const SIGNATURE_VALUE: i32 = 3;
pub const EXPECTED_DIGEST: i32 = 4;
pub const CALCULATED_DIGEST: i32 = 5;

pub const SIGN: i32 = 0;
pub const VERIFY: i32 = 1;
pub const VERIFY_VALUE: i32 = 2;
pub const VERIFY_REFERENCE: i32 = 3;
pub const KEY_INFO: i32 = 6;
pub const KEY_VALUES: i32 = 7;
pub const X509_ENTRIES: i32 = 8;
pub const ISSUER_SERIAL_NUMBER: i32 = 9;

pub const KEY_VALUE_ITEM: i32 = 0;
pub const NAME_ITEM: i32 = 1;
pub const X509_DATA_ITEM: i32 = 2;
pub const CERTIFICATE_ITEM: i32 = 3;
pub const CRL_ITEM: i32 = 4;
pub const ISSUER_SERIAL_ITEM: i32 = 5;
pub const SKI_ITEM: i32 = 6;
pub const SUBJECT_ITEM: i32 = 7;
pub const PGP_ITEM: i32 = 8;
pub const RETRIEVAL_ITEM: i32 = 9;
pub const PGP_ID: i32 = 102;
pub const PGP_PACKET: i32 = 103;
pub const CACHED_DATA: i32 = 104;

pub fn xml_hash_name(uri: &str) -> Option<&'static str> {
    Some(match uri {
        "http://www.w3.org/2000/09/xmldsig#sha1" => "SHA1",
        "http://www.w3.org/2001/04/xmldsig-more#sha224" => "SHA224",
        "http://www.w3.org/2001/04/xmlenc#sha256" => "SHA256",
        "http://www.w3.org/2001/04/xmldsig-more#sha384" => "SHA384",
        "http://www.w3.org/2001/04/xmlenc#sha512" => "SHA512",
        "http://www.w3.org/2001/04/xmlenc#ripemd160" => "RIPEMD160",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-224" => "SHA3-224",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-256" => "SHA3-256",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-384" => "SHA3-384",
        "http://www.w3.org/2007/05/xmldsig-more#sha3-512" => "SHA3-512",
        _ => return None,
    })
}
