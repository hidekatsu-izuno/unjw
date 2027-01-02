import Foundation
import CryptoKit

// The Rust wrappers check the fixed widths before entering Swift.
@_cdecl("unjw_curve_generate")
public func generateCurveKey(_ signing: Int32, _ secret: UnsafeMutablePointer<UInt8>,
                             _ pub: UnsafeMutablePointer<UInt8>) {
    if signing != 0 {
        let key = Curve25519.Signing.PrivateKey()
        key.rawRepresentation.copyBytes(to: secret, count: 32)
        key.publicKey.rawRepresentation.copyBytes(to: pub, count: 32)
    } else {
        let key = Curve25519.KeyAgreement.PrivateKey()
        key.rawRepresentation.copyBytes(to: secret, count: 32)
        key.publicKey.rawRepresentation.copyBytes(to: pub, count: 32)
    }
}

@_cdecl("unjw_x25519")
public func agreeCurveKey(_ secret: UnsafeRawPointer, _ peer: UnsafeRawPointer,
                          _ output: UnsafeMutableRawPointer) -> Int32 {
    do {
        let key = try Curve25519.KeyAgreement.PrivateKey(rawRepresentation: UnsafeRawBufferPointer(start: secret, count: 32))
        let publicKey = try Curve25519.KeyAgreement.PublicKey(rawRepresentation: Data(bytes: peer, count: 32))
        let shared = try key.sharedSecretFromKeyAgreement(with: publicKey)
        shared.withUnsafeBytes { UnsafeMutableRawBufferPointer(start: output, count: 32).copyMemory(from: $0) }
        return 1
    } catch { return 0 }
}

@_cdecl("unjw_ed_sign")
public func signCurveMessage(_ secret: UnsafeRawPointer, _ message: UnsafeRawPointer,
                             _ size: Int, _ output: UnsafeMutablePointer<UInt8>) -> Int32 {
    do {
        let key = try Curve25519.Signing.PrivateKey(rawRepresentation: UnsafeRawBufferPointer(start: secret, count: 32))
        let signature = try key.signature(for: UnsafeRawBufferPointer(start: message, count: size))
        signature.copyBytes(to: output, count: 64)
        return 1
    } catch { return 0 }
}

@_cdecl("unjw_ed_verify")
public func verifyCurveMessage(_ pub: UnsafeRawPointer, _ message: UnsafeRawPointer,
                               _ size: Int, _ signature: UnsafeRawPointer) -> Int32 {
    do {
        let key = try Curve25519.Signing.PublicKey(rawRepresentation: Data(bytes: pub, count: 32))
        return key.isValidSignature(Data(bytes: signature, count: 64),
                                    for: UnsafeRawBufferPointer(start: message, count: size)) ? 1 : 0
    } catch { return -1 }
}
