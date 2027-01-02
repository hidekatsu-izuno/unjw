# unjw modifications

Source is the MIT-licensed schannel 0.1.31 release from crates.io.
The original license is in LICENSE.md.

The JSSE adapter needs the negotiated protocol and IANA cipher suite.
The local changes add a typed QueryContextAttributesW call in security_context.rs
and expose those values through TlsStream in tls_stream.rs. The attribute layout
comes from windows-sys. No SSPI handle leaves the crate.
