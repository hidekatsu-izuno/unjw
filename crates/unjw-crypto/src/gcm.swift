// Minimal C ABI for the Swift-only CryptoKit authenticated encryption API.
import CryptoKit
import Foundation

@_cdecl("unjw_apple_gcm")
public func unjwAppleGCM(
    _ encrypt: Int32, _ key: UnsafeRawPointer, _ keySize: Int,
    _ iv: UnsafeRawPointer, _ ivSize: Int,
    _ aad: UnsafeRawPointer, _ aadSize: Int,
    _ input: UnsafeRawPointer, _ size: Int,
    _ output: UnsafeMutableRawPointer, _ capacity: Int
) -> Int32 {
    do {
        let secret = SymmetricKey(data: UnsafeRawBufferPointer(start: key, count: keySize))
        let nonce = try AES.GCM.Nonce(data: Data(bytes: iv, count: ivSize))
        let header = Data(bytes: aad, count: aadSize)
        let dest = output.assumingMemoryBound(to: UInt8.self)
        if encrypt != 0 {
            guard capacity == size + 16 else { return 3 }
            let box = try AES.GCM.seal(Data(bytes: input, count: size), using: secret,
                                       nonce: nonce, authenticating: header)
            guard box.ciphertext.count == size, box.tag.count == 16 else { return 3 }
            box.ciphertext.copyBytes(to: dest, count: size)
            box.tag.copyBytes(to: dest.advanced(by: size), count: 16)
        } else {
            guard size >= 16, capacity == size - 16 else { return 3 }
            let box = try AES.GCM.SealedBox(nonce: nonce,
                ciphertext: Data(bytes: input, count: capacity),
                tag: Data(bytes: input.advanced(by: capacity), count: 16))
            let plain = try AES.GCM.open(box, using: secret, authenticating: header)
            guard plain.count == capacity else { return 3 }
            if capacity > 0 { plain.copyBytes(to: dest, count: capacity) }
        }
        return 0
    } catch CryptoKitError.authenticationFailure {
        return 1
    } catch CryptoKitError.incorrectParameterSize {
        return 2
    } catch {
        return 3
    }
}

@_cdecl("unjw_ec_public")
public func ecPublic(_ scalar: UnsafeRawPointer, _ length: Int,
                     _ output: UnsafeMutablePointer<UInt8>, _ size: Int) -> Int32 {
    do {
        let raw = Data(bytes: scalar, count: length)
        let point: Data
        switch length {
        case 32: point = try P256.Signing.PrivateKey(rawRepresentation: raw).publicKey.x963Representation
        case 48: point = try P384.Signing.PrivateKey(rawRepresentation: raw).publicKey.x963Representation
        case 66: point = try P521.Signing.PrivateKey(rawRepresentation: raw).publicKey.x963Representation
        default: return -1
        }
        guard point.count == size else { return -1 }
        point.copyBytes(to: output, count: size)
        return 0
    } catch { return -1 }
}
