import Foundation
import Security

// No Keychain entry is requested. External representation is PKCS #1 for RSA.
@_cdecl("unjw_sec_generate")
public func unjwSecGenerate(
    _ bits: Int32, _ priv: UnsafeMutablePointer<UInt8>, _ privCap: Int,
    _ privLen: UnsafeMutablePointer<Int>, _ pub: UnsafeMutablePointer<UInt8>,
    _ pubCap: Int, _ pubLen: UnsafeMutablePointer<Int>
) -> Int32 {
    let attributes = [kSecAttrKeyType: kSecAttrKeyTypeRSA,
                      kSecAttrKeySizeInBits: bits] as [CFString: Any]
    guard let key = SecKeyCreateRandomKey(attributes as CFDictionary, nil),
          let publicKey = SecKeyCopyPublicKey(key),
          let sk = SecKeyCopyExternalRepresentation(key, nil) as Data?,
          let pk = SecKeyCopyExternalRepresentation(publicKey, nil) as Data?,
          sk.count <= privCap, pk.count <= pubCap else { return -1 }
    sk.copyBytes(to: priv, count: sk.count)
    pk.copyBytes(to: pub, count: pk.count)
    privLen.pointee = sk.count
    pubLen.pointee = pk.count
    return 0
}

@_cdecl("unjw_sec_accepts_rsa_private")
public func unjwSecAcceptsRsaPrivate(_ bytes: UnsafeRawPointer, _ count: Int) -> Int32 {
    let attributes = [kSecAttrKeyType: kSecAttrKeyTypeRSA,
                      kSecAttrKeyClass: kSecAttrKeyClassPrivate]
    let data = Data(bytes: bytes, count: count)
    return SecKeyCreateWithData(data as CFData, attributes as CFDictionary, nil) == nil ? 0 : 1
}

@_cdecl("unjw_sec_signature")
public func unjwSecSignature(
    _ sign: Int32, _ pss: Int32, _ key: UnsafeRawPointer, _ keyLen: Int,
    _ digest: UnsafeRawPointer, _ len: Int, _ sig: UnsafeMutablePointer<UInt8>,
    _ sigLen: Int
) -> Int32 {
    guard let algorithm = rsaAlgorithm(pss, len) else { return -1 }
    let attributes = [kSecAttrKeyType: kSecAttrKeyTypeRSA,
                      kSecAttrKeyClass: sign == 1 ? kSecAttrKeyClassPrivate : kSecAttrKeyClassPublic]
    guard let object = SecKeyCreateWithData(Data(bytes: key, count: keyLen) as CFData,
                                           attributes as CFDictionary, nil),
          SecKeyIsAlgorithmSupported(object, sign == 1 ? .sign : .verify, algorithm)
          else { return -1 }
    let hash = Data(bytes: digest, count: len) as CFData
    if sign == 1 {
        guard let result = SecKeyCreateSignature(object, algorithm, hash, nil) as Data?,
              result.count <= sigLen else { return -1 }
        result.copyBytes(to: sig, count: result.count)
        return Int32(result.count)
    }
    return SecKeyVerifySignature(object, algorithm, hash,
        Data(bytes: sig, count: sigLen) as CFData, nil) ? 1 : 0
}

private func ecKey(_ input: UnsafeRawPointer, _ length: Int, _ isPrivate: Bool) -> SecKey? {
    let attr = [kSecAttrKeyType: kSecAttrKeyTypeECSECPrimeRandom,
                kSecAttrKeyClass: isPrivate ? kSecAttrKeyClassPrivate : kSecAttrKeyClassPublic]
    return SecKeyCreateWithData(Data(bytes: input, count: length) as CFData, attr as CFDictionary, nil)
}

@_cdecl("unjw_ec_generate")
public func unjwEcGenerate(_ bits: Int32, _ output: UnsafeMutablePointer<UInt8>, _ size: Int) -> Int32 {
    let attr = [kSecAttrKeyType: kSecAttrKeyTypeECSECPrimeRandom,
                kSecAttrKeySizeInBits: bits] as [CFString: Any]
    guard let key = SecKeyCreateRandomKey(attr as CFDictionary, nil),
          let value = SecKeyCopyExternalRepresentation(key, nil) as Data?,
          value.count == size else { return -1 }
    value.copyBytes(to: output, count: size)
    return 0
}

@_cdecl("unjw_ec_derive")
public func unjwEcDerive(
    _ privateBytes: UnsafeRawPointer, _ privateSize: Int, _ peer: UnsafeRawPointer,
    _ peerSize: Int, _ output: UnsafeMutablePointer<UInt8>, _ size: Int
) -> Int32 {
    guard let key = ecKey(privateBytes, privateSize, true),
          let other = ecKey(peer, peerSize, false),
          let secret = SecKeyCopyKeyExchangeResult(key, .ecdhKeyExchangeStandard, other,
                                                   [:] as CFDictionary, nil) as Data?,
          secret.count == size else { return -1 }
    secret.copyBytes(to: output, count: size)
    return 0
}

@_cdecl("unjw_ec_signature")
public func unjwEcSignature(
    _ sign: Int32, _ key: UnsafeRawPointer, _ keyLen: Int,
    _ digest: UnsafeRawPointer, _ len: Int,
    _ sig: UnsafeMutablePointer<UInt8>, _ cap: Int
) -> Int32 {
    guard let object = ecKey(key, keyLen, sign == 1) else { return -1 }
    let hash = Data(bytes: digest, count: len) as CFData
    if sign == 1 {
        guard let result = SecKeyCreateSignature(object, .ecdsaSignatureDigestX962, hash, nil) as Data?,
              result.count <= cap else { return -1 }
        result.copyBytes(to: sig, count: result.count)
        return Int32(result.count)
    }
    return SecKeyVerifySignature(object, .ecdsaSignatureDigestX962, hash,
        Data(bytes: sig, count: cap) as CFData, nil) ? 1 : 0
}

private func rsaAlgorithm(_ pss: Int32, _ len: Int) -> SecKeyAlgorithm? {
    let algorithm: SecKeyAlgorithm
    switch len {
    case 20: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA1 : .rsaSignatureDigestPKCS1v15SHA1
    case 28: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA224 : .rsaSignatureDigestPKCS1v15SHA224
    case 32: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA256 : .rsaSignatureDigestPKCS1v15SHA256
    case 48: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA384 : .rsaSignatureDigestPKCS1v15SHA384
    case 64: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA512 : .rsaSignatureDigestPKCS1v15SHA512
    default: return nil
    }
    return algorithm
}

@_cdecl("unjw_identity")
public func unjwIdentity(
    _ cert: UnsafeRawPointer, _ length: Int, _ mode: Int32, _ digest: UnsafeRawPointer,
    _ size: Int, _ output: UnsafeMutablePointer<UInt8>, _ cap: Int
) -> Int32 {
    let der = Data(bytes: cert, count: length)
    guard let certificate = SecCertificateCreateWithData(nil, der as CFData) else { return -1 }
    var identity: SecIdentity?
    var actual: SecCertificate?
    var key: SecKey?
    guard SecIdentityCreateWithCertificate(nil, certificate, &identity) == errSecSuccess,
          let identity = identity,
          SecIdentityCopyCertificate(identity, &actual) == errSecSuccess,
          let actual = actual, SecCertificateCopyData(actual) as Data == der,
          SecIdentityCopyPrivateKey(identity, &key) == errSecSuccess,
          let key = key else { return -1 }
    if size == 0 { return 0 }
    let algorithm: SecKeyAlgorithm? = mode == 2 ? .ecdsaSignatureDigestX962 : rsaAlgorithm(mode, size)
    let hash = Data(bytes: digest, count: size) as CFData
    guard let algorithm = algorithm, SecKeyIsAlgorithmSupported(key, .sign, algorithm),
          let signature = SecKeyCreateSignature(key, algorithm, hash, nil) as Data?,
          signature.count <= cap else { return -1 }
    signature.copyBytes(to: output, count: signature.count)
    return Int32(signature.count)
}

// Match JAR signers without making the OS trust store a prerequisite for
// self-signed JARs. The caller handles trust and timestamp policy separately.
@_cdecl("unjw_verify_cms")
public func unjwVerifyCMS(
    _ block: UnsafeRawPointer, _ length: Int, _ data: UnsafeRawPointer, _ size: Int,
    _ attached: Int32, _ certs: UnsafePointer<UnsafePointer<UInt8>>,
    _ lengths: UnsafePointer<Int>, _ count: Int
) -> Int32 {
    var decoder: CMSDecoder?
    guard CMSDecoderCreate(&decoder) == errSecSuccess, let decoder = decoder else { return 0 }
    let bytes = Data(bytes: data, count: size)
    if attached == 0 && CMSDecoderSetDetachedContent(decoder, bytes as CFData) != errSecSuccess {
        return 0
    }
    var total = 0
    guard CMSDecoderUpdateMessage(decoder, block, length) == errSecSuccess,
          CMSDecoderFinalizeMessage(decoder) == errSecSuccess,
          CMSDecoderGetNumSigners(decoder, &total) == errSecSuccess,
          total == count else { return 0 }
    if attached != 0 {
        var content: CFData?
        guard CMSDecoderCopyContent(decoder, &content) == errSecSuccess,
              let content = content, content as Data == bytes else { return 0 }
    }
    let policy = SecPolicyCreateBasicX509()
    for i in 0..<count {
        var status = CMSSignerStatus(rawValue: 0)!
        var trust: SecTrust?
        var cert: SecCertificate?
        guard CMSDecoderCopySignerStatus(decoder, i, policy, false, &status, &trust, nil) == errSecSuccess,
              status.rawValue == 1,
              CMSDecoderCopySignerCert(decoder, i, &cert) == errSecSuccess,
              let cert = cert,
              SecCertificateCopyData(cert) as Data == Data(bytes: certs[i], count: lengths[i])
              else { return 0 }
    }
    return 1
}

@_cdecl("unjw_sec_accepts_public")
public func unjwSecAcceptsPublic(_ bytes: UnsafeRawPointer, _ count: Int, _ ec: Int32) -> Int32 {
    let attributes = [kSecAttrKeyType: ec != 0 ? kSecAttrKeyTypeECSECPrimeRandom : kSecAttrKeyTypeRSA,
                      kSecAttrKeyClass: kSecAttrKeyClassPublic]
    let data = Data(bytes: bytes, count: count)
    guard let key = SecKeyCreateWithData(data as CFData, attributes as CFDictionary, nil),
          let exported = SecKeyCopyExternalRepresentation(key, nil) as Data? else { return 0 }
    return data == exported ? 1 : 0
}
