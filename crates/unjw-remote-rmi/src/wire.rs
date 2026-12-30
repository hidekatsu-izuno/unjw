use super::{Id, Server};

// All names emitted here are ASCII (including numeric endpoint addresses).
pub fn utf(out: &mut Vec<u8>, text: &str) {
    out.extend((text.len() as u16).to_be_bytes());
    out.extend(text.as_bytes());
}

fn descriptor(out: &mut Vec<u8>, class: &str, uid: u64, flags: u8) {
    out.push(0x72);
    utf(out, class);
    out.extend(uid.to_be_bytes());
    out.extend([flags, 0, 0, 0x70, 0x78]);
}

fn block(out: &mut Vec<u8>, data: &[u8]) {
    if data.len() <= 255 {
        out.extend([0x77, data.len() as u8]);
    } else {
        out.push(0x7a);
        out.extend((data.len() as u32).to_be_bytes());
    }
    out.extend(data);
}

pub fn stub(server: &Server, id: Id) -> Vec<u8> {
    let mut out = vec![0x51, 0xac, 0xed, 0, 5];
    block(&mut out, &RETURN);
    out.push(0x73);
    let class = if id == server.id {
        "javax.management.remote.rmi.RMIServerImpl_Stub"
    } else {
        "javax.management.remote.rmi.RMIConnectionImpl_Stub"
    };
    descriptor(&mut out, class, 2, 2);
    descriptor(
        &mut out,
        "java.rmi.server.RemoteStub",
        0xe9fedcc98be1651a,
        2,
    );
    descriptor(
        &mut out,
        "java.rmi.server.RemoteObject",
        0xd361b4910c61331e,
        3,
    );
    out.push(0x70);
    let mut data = Vec::new();
    if server.tls {
        utf(&mut data, "UnicastRef2");
        data.push(1);
    } else {
        utf(&mut data, "UnicastRef");
    }
    data.extend(&server.endpoint);
    if server.tls {
        block(&mut out, &data);
        data.clear();
        out.push(0x73);
        descriptor(
            &mut out,
            "javax.rmi.ssl.SslRMIClientSocketFactory",
            0x8caab4bb8185250f,
            2,
        );
        out.push(0x70);
    }
    data.extend(id);
    data.push(0);
    block(&mut out, &data);
    out.push(0x78);
    out
}

// Normal return and a zero UID. Serialized guest values use the same block.
pub const RETURN: [u8; 15] = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// JRMP return envelope. The stream header precedes the return UID block.
pub fn result(primitive: &[u8], text: Option<&[u8]>) -> Vec<u8> {
    let mut out = vec![0x51, 0xac, 0xed, 0, 5];
    let mut data = RETURN.to_vec();
    data.extend(primitive);
    block(&mut out, &data);
    if let Some(text) = text {
        out.push(0x74);
        out.extend(text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primitive_and_text_replies() {
        let mut prefix = vec![0x51, 0xac, 0xed, 0, 5, 0x77, 15];
        prefix.extend(RETURN);
        assert_eq!(result(&[], None), prefix);
        let mut text = prefix.clone();
        text.extend(b"\x74\0\x031.0");
        assert_eq!(result(&[], Some(b"\0\x031.0")), text);
        prefix[6] = 16;
        prefix.push(1);
        assert_eq!(result(&[1], None), prefix);
    }
}
