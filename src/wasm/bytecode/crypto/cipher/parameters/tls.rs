//! Initialized AlgorithmParameters supplied to JSSE constraint callbacks.
//! Keep the immutable spec in the payload slot and derive fresh DER on demand.
use super::*;
use crate::wasm::archive_runtime::tls_algorithms::FFDHE;
use W::*;
// Public SEC 2 domain parameters in Java constructor order (p, a, b, Gx, Gy, n).
// Keep them available to cross-compilers, independent of the host's enabled groups.
const P256: [&str; 6] = [
    "115792089210356248762697446949407573530086143415290314195533631308867097853951",
    "115792089210356248762697446949407573530086143415290314195533631308867097853948",
    "41058363725152142129326129780047268409114441015993725554835256314039467401291",
    "48439561293906451759052585252797914202762949526041747995844080717082404635286",
    "36134250956749795798585127919587881956611106672985015071877198253568414405109",
    "115792089210356248762697446949407573529996955224135760342422259061068512044369",
];
const P384: [&str; 6] = [
    "39402006196394479212279040100143613805079739270465446667948293404245721771496870329047266088258938001861606973112319",
    "39402006196394479212279040100143613805079739270465446667948293404245721771496870329047266088258938001861606973112316",
    "27580193559959705877849011840389048093056905856361568521428707301988689241309860865136260764883745107765439761230575",
    "26247035095799689268623156744566981891852923491109213387815615900925518854738050089022388053975719786650872476732087",
    "8325710961489029985546751289520108179287853048861315594709205902480503199884419224438643760392947333078086511627871",
    "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942643",
];
const P521: [&str; 6] = [
    "6864797660130609714981900799081393217269435300143305409394463459185543183397656052122559640661454554977296311391480858037121987999716643812574028291115057151",
    "6864797660130609714981900799081393217269435300143305409394463459185543183397656052122559640661454554977296311391480858037121987999716643812574028291115057148",
    "1093849038073734274511112390766805569936207598951683748994586394495953116150735016013708737573759623248592132296706313309438452531591012912142327488478985984",
    "2661740802050217063228768716723360960729859168756973147706671368418802944996427808491545080627771902352094241225065558662157113545570916814161637315895999846",
    "3757180025770020463545507224491183603594455134769762486694567779615544477440556316691234405012945539562144444537289428522585666729196580810124344277578376784",
    "6864797660130609714981900799081393217269435300143305409394463459185543183397655394245057746333217197532963996371363321113864768612440380340372808892707005449",
];

const CURVES: [(&str, &str, &[&str; 6], &[u8]); 3] = [
    (
        "secp256r1",
        "1.2.840.10045.3.1.7",
        &P256,
        &[6, 8, 42, 134, 72, 206, 61, 3, 1, 7],
    ),
    (
        "secp384r1",
        "1.3.132.0.34",
        &P384,
        &[6, 5, 43, 129, 4, 0, 34],
    ),
    (
        "secp521r1",
        "1.3.132.0.35",
        &P521,
        &[6, 5, 43, 129, 4, 0, 35],
    ),
];
const HASHES: [(&str, &str, u8); 3] = [
    ("sha256", "SHA-256", 32),
    ("sha384", "SHA-384", 48),
    ("sha512", "SHA-512", 64),
];
const EC: i32 = jce::PARAM_GCM + 1;
const PSS: i32 = EC + CURVES.len() as i32;

const DH: i32 = PSS + HASHES.len() as i32;

pub(in crate::wasm::bytecode::crypto) fn kind(algorithm: &str, name: &str) -> Option<i32> {
    match algorithm {
        "DiffieHellman" => FFDHE
            .iter()
            .position(|g| g.0 == name)
            .map(|i| DH + i as i32),
        "EC" => CURVES
            .iter()
            .position(|curve| curve.0 == name)
            .map(|i| EC + i as i32),
        "RSASSA-PSS" => HASHES
            .iter()
            .position(|hash| name.ends_with(hash.0))
            .map(|i| PSS + i as i32),
        _ => None,
    }
}

pub(in crate::wasm::bytecode::crypto) fn emit<R: Read + Seek>(
    kind: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    if kind >= DH {
        // Defer materializing the large integers until getParameterSpec.
        c.extend([
            literal("DiffieHellman", l),
            I32Const(kind),
            literal(FFDHE[(kind - DH) as usize].0, l),
        ]);
    } else if kind < PSS {
        let (name, oid, _, _) = CURVES[(kind - EC) as usize];
        let curve = if l.classes.target_release() >= 25 {
            name
        } else {
            oid
        };
        c.extend([
            literal("EC", l),
            I32Const(kind),
            literal(curve, l),
            StructNew(instance(EcGenParameterSpec, l)),
        ]);
    } else {
        let (_, hash, salt) = HASHES[(kind - PSS) as usize];
        c.extend([
            literal("RSASSA-PSS", l),
            I32Const(kind),
            literal(hash, l),
            literal("MGF1", l),
            literal(hash, l),
            StructNew(instance(MgfParameterSpec, l)),
            I32Const(salt.into()),
            I32Const(1),
            StructNew(instance(PssParameterSpec, l)),
        ]);
    }
    c.extend([
        I32Const(0),
        NULL,
        NULL,
        StructNew(instance(AlgorithmParameters, l)),
    ]);
}

fn dh_der(pem: &[u8]) -> Result<Vec<u8>> {
    let payload = std::str::from_utf8(pem)?
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<String>();
    Ok(unjw_crypto::base64::decode_block(&payload)?)
}

pub(super) fn encoded(class: u32, bytes: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    let mut return_der = |kind: i32, der: &[u8]| {
        field(class, KIND, 0, c);
        c.extend([I32Const(kind), I32Eq, If(BlockType::Empty)]);
        c.extend(der.iter().map(|&b| I32Const(b.into())));
        c.extend([
            ArrayNewFixed {
                array_type_index: bytes,
                array_size: der.len() as u32,
            },
            Return,
            End,
        ]);
    };
    for (i, curve) in CURVES.iter().enumerate() {
        return_der(EC + i as i32, curve.3);
    }
    for (i, &(_, _, salt)) in HASHES.iter().enumerate() {
        // RSASSA-PSS-params with matching SHA-2 and MGF1 digests, default trailer.
        let hash = [
            0x30,
            13,
            6,
            9,
            96,
            134,
            72,
            1,
            101,
            3,
            4,
            2,
            i as u8 + 1,
            5,
            0,
        ];
        let mut der = vec![0x30, 52, 0xa0, 15];
        der.extend(hash);
        der.extend([0xa1, 28, 0x30, 26, 6, 9, 42, 134, 72, 134, 247, 13, 1, 1, 8]);
        der.extend(hash);
        der.extend([0xa2, 3, 2, 1, salt]);
        return_der(PSS + i as i32, &der);
    }
    for (i, &(_, pem)) in FFDHE.iter().enumerate() {
        return_der(DH + i as i32, &dh_der(pem)?);
    }
    Ok(())
}

pub(super) fn spec<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, KIND, 0, c);
    c.extend([
        I32Const(jce::PARAM_CERT_PSS),
        I32Eq,
        If(BlockType::Empty),
        LocalGet(2),
        cast(l.classes.load("[B")?),
        I32Const(0),
        ArrayNewDefault(l.classes.load("[C")?),
        Call(l.import(Import::CertificatePssSpec)),
        LocalSet(4),
        StructNew(l.runtime_string()),
        StructNew(instance(MgfParameterSpec, l)),
        LocalSet(3),
        StructNew(l.runtime_string()),
        literal("MGF1", l),
        LocalGet(3),
        LocalGet(4),
        I32Const(1),
        StructNew(instance(PssParameterSpec, l)),
        LocalSet(2),
        End,
    ]);
    field(class, KIND, 0, c);
    c.extend([I32Const(DH), I32GeS, If(BlockType::Empty)]);
    let spec = instance(DhParameters, l);
    c.extend([
        LocalGet(1),
        Call(l.class_mirror(spec).1),
        Call(virtual_call(
            Builtin::Class,
            "isAssignableFrom",
            "(Ljava/lang/Class;)Z",
            l,
        )?),
        I32Eqz,
    ]);
    fail_if(SPEC_ERROR, l, c);
    let (big, init) = crate::wasm::bytecode::collections::constructor(
        class,
        Builtin::Crypto(BigInteger),
        "(Ljava/lang/String;I)V",
        l,
    )?;
    for (i, &(_, pem)) in FFDHE.iter().enumerate() {
        let der = dh_der(pem)?;
        let mut fields = unjw_crypto::read_element(&mut der.as_slice(), 0x30)
            .ok_or_else(|| anyhow::anyhow!("invalid bundled DH group"))?;
        field(class, KIND, 0, c);
        c.extend([I32Const(DH + i as i32), I32Eq, If(BlockType::Empty)]);
        for _ in 0..2 {
            let value = unjw_crypto::read_element(&mut fields, 2)
                .ok_or_else(|| anyhow::anyhow!("missing DH parameter"))?;
            let hex = num_bigint::BigUint::from_bytes_be(value).to_str_radix(16);
            c.extend([
                l.new_object(big),
                LocalTee(3),
                literal(&hex, l),
                I32Const(16),
                Call(init),
                LocalGet(3),
            ]);
        }
        c.extend([I32Const(0), StructNew(spec), Return, End]);
    }
    c.push(End);
    let ec = instance(EcParameterSpec, l);
    field(class, KIND, 0, c);
    c.extend([I32Const(EC), I32GeS, If(BlockType::Empty)]);
    field(class, KIND, 0, c);
    c.extend([I32Const(PSS), I32LtS, If(BlockType::Empty)]);
    for accepted in [
        ec,
        l.classes
            .load_builtin(Builtin::Crypto(AlgorithmParameterSpec)),
        l.classes.load_builtin(Builtin::Object),
    ] {
        c.extend([LocalGet(1), Call(l.class_mirror(accepted).1), RefEq]);
        if accepted != ec {
            c.push(I32Or);
        }
    }
    c.push(If(BlockType::Empty));
    for (i, curve) in CURVES.iter().enumerate() {
        field(class, KIND, 0, c);
        c.extend([I32Const(EC + i as i32), I32Eq, If(BlockType::Empty)]);
        explicit_curve(class, curve.2, l, c)?;
        c.extend([Return, End]);
    }
    c.extend([End, End, End]);
    field(class, KIND, 0, c);
    c.extend([I32Const(jce::PARAM_GCM), I32GtS]);
    field(class, KIND, 0, c);
    c.extend([
        I32Const(jce::PARAM_CERT_PSS),
        I32LeS,
        I32Or,
        If(BlockType::Empty),
        LocalGet(1),
        LocalGet(2),
        Call(virtual_call(
            Builtin::Class,
            "isInstance",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        I32Eqz,
    ]);
    fail_if(SPEC_ERROR, l, c);
    c.extend([LocalGet(2), Return, End]);
    Ok(())
}

// Only constants are embedded. No key material or native pointer is retained.
fn explicit_curve<R: Read + Seek>(
    class: u32,
    parameters: &[&str; 6],
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (big, init) = crate::wasm::bytecode::collections::constructor(
        class,
        Builtin::Crypto(BigInteger),
        "(Ljava/lang/String;)V",
        l,
    )?;
    for (i, number) in parameters.iter().enumerate() {
        c.extend([
            l.new_object(big),
            LocalTee(3),
            literal(number, l),
            Call(init),
            LocalGet(3),
        ]);
        match i {
            0 => c.push(StructNew(instance(EcFieldFp, l))),
            2 => c.extend([NULL, StructNew(instance(EllipticCurve, l))]),
            4 => c.push(StructNew(instance(EcPoint, l))),
            _ => {}
        }
    }
    c.extend([I32Const(1), StructNew(instance(EcParameterSpec, l))]);
    Ok(())
}
