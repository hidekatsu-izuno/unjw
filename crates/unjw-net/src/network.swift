import Foundation
import Network
import Security

public typealias Completion = @convention(c) (UnsafeMutableRawPointer, Int32, UnsafeRawPointer?, Int) -> Void

@_cdecl("unjw_nw_connect")
public func connectTLS(_ host: UnsafePointer<CChar>, _ address: UnsafePointer<CChar>?, _ local: UnsafePointer<CChar>?, _ port: UInt16, _ preferH2: Int32, _ tls13Only: Int32,
                       _ suites: UnsafePointer<UInt16>, _ count: Int,
                       _ roots: UnsafePointer<UnsafePointer<UInt8>>, _ lengths: UnsafePointer<Int>,
                       _ rootCount: Int, _ context: UnsafeMutableRawPointer,
                       _ done: @escaping Completion) -> UnsafeMutableRawPointer? {
    guard let number = NWEndpoint.Port(rawValue: port) else { return nil }
    let tls = NWProtocolTLS.Options()
    if rootCount > 0 {
        var certificates = [SecCertificate]()
        for i in 0..<rootCount {
            let data = Data(bytes: roots[i], count: lengths[i])
            guard let cert = SecCertificateCreateWithData(nil, data as CFData) else { return nil }
            certificates.append(cert)
        }
        let anchors = certificates as CFArray
        let hostname = String(cString: host)
        sec_protocol_options_set_verify_block(tls.securityProtocolOptions, { _, peer, finish in
            let trust = sec_trust_copy_ref(peer).takeRetainedValue()
            let policy = SecPolicyCreateSSL(true, hostname as CFString)
            guard SecTrustSetPolicies(trust, policy) == errSecSuccess,
                  SecTrustSetNetworkFetchAllowed(trust, false) == errSecSuccess,
                  SecTrustSetAnchorCertificates(trust, anchors) == errSecSuccess,
                  SecTrustSetAnchorCertificatesOnly(trust, true) == errSecSuccess else {
                finish(false)
                return
            }
            finish(SecTrustEvaluateWithError(trust, nil))
        }, DispatchQueue(label: "unjw.network.trust"))
    }
    sec_protocol_options_set_min_tls_protocol_version(tls.securityProtocolOptions, tls13Only != 0 ? .TLSv13 : .TLSv12)
    sec_protocol_options_set_max_tls_protocol_version(tls.securityProtocolOptions, .TLSv13)
    for index in 0..<count {
        guard let suite = tls_ciphersuite_t(rawValue: suites[index]) else { return nil }
        sec_protocol_options_append_tls_ciphersuite(tls.securityProtocolOptions, suite)
    }
    if preferH2 != 0 {
        sec_protocol_options_add_tls_application_protocol(tls.securityProtocolOptions, "h2")
    }
    sec_protocol_options_add_tls_application_protocol(tls.securityProtocolOptions, "http/1.1")
    let destination: NWEndpoint.Host
    if let address = address {
        // Never resolve a name again after the guest policy has selected an IP.
        let literal = String(cString: address)
        if let ip = IPv4Address(literal) {
            destination = .ipv4(ip)
        } else if let ip = IPv6Address(literal) {
            destination = .ipv6(ip)
        } else {
            return nil
        }
        sec_protocol_options_set_tls_server_name(tls.securityProtocolOptions, host)
    } else {
        destination = NWEndpoint.Host(String(cString: host))
    }
    let parameters = NWParameters(tls: tls, tcp: NWProtocolTCP.Options())
    if let local = local {
        let literal = String(cString: local)
        let source: NWEndpoint.Host
        if let ip = IPv4Address(literal) {
            source = .ipv4(ip)
        } else if let ip = IPv6Address(literal) {
            source = .ipv6(ip)
        } else {
            return nil
        }
        parameters.requiredLocalEndpoint = .hostPort(host: source, port: .any)
    }
    let connection = NWConnection(host: destination, port: number, using: parameters)
    // All state changes are serialized on this queue. Report the first terminal
    // handshake event once, including cancellation while the Rust future waits.
    var sent = false
    connection.stateUpdateHandler = { state in
        if sent { return }
        switch state {
        case .ready:
            sent = true
            done(context, 0, nil, 0)
        // A Java connect is one attempt. Let the caller try the next
        // authorized endpoint when this route is currently unavailable.
        case .waiting(_), .failed(_), .cancelled:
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
    if leaf == 2 {
        let version = sec_protocol_metadata_get_negotiated_tls_protocol_version(metadata).rawValue
        let suite = sec_protocol_metadata_get_negotiated_tls_ciphersuite(metadata).rawValue
        let words = [UInt16(version).bigEndian, UInt16(suite).bigEndian]
        words.withUnsafeBytes { done(context, 0, $0.baseAddress, $0.count) }
        return
    }
    var der: Data?
    _ = sec_protocol_metadata_access_peer_certificate_chain(metadata) { certificate in
        if leaf == 1 && der != nil { return }
        let cert = sec_certificate_copy_ref(certificate).takeRetainedValue()
        let bytes = SecCertificateCopyData(cert) as Data
        if leaf == 1 {
            der = bytes
        } else {
            if der == nil { der = Data() }
            var size = UInt32(bytes.count).bigEndian
            withUnsafeBytes(of: &size) { der?.append(contentsOf: $0) }
            der?.append(bytes)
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
