import Foundation
import Network
import Security

public typealias Completion = @convention(c) (UnsafeMutableRawPointer, Int32, UnsafeRawPointer?, Int) -> Void

@_cdecl("unjw_nw_connect")
public func connectTLS(_ host: UnsafePointer<CChar>, _ port: UInt16, _ preferH2: Int32, _ context: UnsafeMutableRawPointer,
                       _ done: @escaping Completion) -> UnsafeMutableRawPointer? {
    guard let number = NWEndpoint.Port(rawValue: port) else { return nil }
    let tls = NWProtocolTLS.Options()
    sec_protocol_options_set_min_tls_protocol_version(tls.securityProtocolOptions, .TLSv12)
    if preferH2 != 0 {
        sec_protocol_options_add_tls_application_protocol(tls.securityProtocolOptions, "h2")
    }
    sec_protocol_options_add_tls_application_protocol(tls.securityProtocolOptions, "http/1.1")
    let connection = NWConnection(host: NWEndpoint.Host(String(cString: host)), port: number,
                                  using: NWParameters(tls: tls, tcp: NWProtocolTCP.Options()))
    // All state changes are serialized on this queue. Report the first terminal
    // handshake event once, including cancellation while the Rust future waits.
    var sent = false
    connection.stateUpdateHandler = { state in
        if sent { return }
        switch state {
        case .ready:
            sent = true
            done(context, 0, nil, 0)
        case .failed(_), .cancelled:
            sent = true
            done(context, -1, nil, 0)
        default: break
        }
    }
    connection.start(queue: DispatchQueue(label: "unjw.network.tls"))
    return Unmanaged.passRetained(connection).toOpaque()
}

@_cdecl("unjw_nw_receive")
public func receiveTLS(_ handle: UnsafeMutableRawPointer, _ context: UnsafeMutableRawPointer, _ done: @escaping Completion) {
    let connection = Unmanaged<NWConnection>.fromOpaque(handle).takeUnretainedValue()
    connection.receive(minimumIncompleteLength: 1, maximumLength: 16384) { bytes, _, complete, error in
        if let bytes = bytes, !bytes.isEmpty {
            bytes.withUnsafeBytes { done(context, 0, $0.baseAddress, $0.count) }
        } else {
            done(context, error == nil && complete ? 0 : -1, nil, 0)
        }
    }
}

@_cdecl("unjw_nw_send")
public func sendTLS(_ handle: UnsafeMutableRawPointer, _ bytes: UnsafeRawPointer?, _ len: Int,
                    _ context: UnsafeMutableRawPointer, _ done: @escaping Completion) {
    let connection = Unmanaged<NWConnection>.fromOpaque(handle).takeUnretainedValue()
    let data = bytes.map { Data(bytes: $0, count: len) }
    connection.send(content: data, contentContext: data == nil ? .finalMessage : .defaultMessage,
                    isComplete: true, completion: .contentProcessed { error in
        done(context, error == nil ? 0 : -1, nil, 0)
    })
}

// Copy on demand, outside the stream's receive queue. Do not override
// Network.framework's hostname or trust evaluation.
@_cdecl("unjw_nw_metadata")
public func metadataTLS(_ handle: UnsafeMutableRawPointer, _ leaf: Int32,
                        _ context: UnsafeMutableRawPointer, _ done: Completion) {
    let connection = Unmanaged<NWConnection>.fromOpaque(handle).takeUnretainedValue()
    guard let tls = connection.metadata(definition: NWProtocolTLS.definition) as? NWProtocolTLS.Metadata else {
        done(context, -1, nil, 0)
        return
    }
    let metadata = tls.securityProtocolMetadata
    if leaf == 0 {
        if let name = sec_protocol_metadata_get_negotiated_protocol(metadata) {
            done(context, 0, name, strlen(name))
        } else {
            done(context, 0, nil, 0)
        }
        return
    }
    var der: Data?
    _ = sec_protocol_metadata_access_peer_certificate_chain(metadata) { certificate in
        if der == nil {
            let cert = sec_certificate_copy_ref(certificate).takeRetainedValue()
            der = SecCertificateCopyData(cert) as Data
        }
    }
    guard let bytes = der else {
        done(context, -1, nil, 0)
        return
    }
    bytes.withUnsafeBytes { done(context, 0, $0.baseAddress, $0.count) }
}

@_cdecl("unjw_nw_close")
public func closeTLS(_ handle: UnsafeMutableRawPointer) {
    let connection = Unmanaged<NWConnection>.fromOpaque(handle).takeRetainedValue()
    connection.cancel()
}
