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

@_cdecl("unjw_sec_signature")
public func unjwSecSignature(
    _ sign: Int32, _ pss: Int32, _ key: UnsafeRawPointer, _ keyLen: Int,
    _ digest: UnsafeRawPointer, _ len: Int, _ sig: UnsafeMutablePointer<UInt8>,
    _ sigLen: Int
) -> Int32 {
    let algorithm: SecKeyAlgorithm
    switch len {
    case 20: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA1 : .rsaSignatureDigestPKCS1v15SHA1
    case 28: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA224 : .rsaSignatureDigestPKCS1v15SHA224
    case 32: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA256 : .rsaSignatureDigestPKCS1v15SHA256
    case 48: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA384 : .rsaSignatureDigestPKCS1v15SHA384
    case 64: algorithm = pss == 1 ? .rsaSignatureDigestPSSSHA512 : .rsaSignatureDigestPKCS1v15SHA512
    default: return -1
    }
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
