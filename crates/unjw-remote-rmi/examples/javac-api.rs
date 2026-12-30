//! Emit only the public signature needed on javac's compilation class path.
//! Deliberately no Code attributes. Never include this file in the application.
#[path = "../src/api.rs"]
mod api;
use std::{
    io::{self, Write},
    path::PathBuf,
};
fn word(data: &mut Vec<u8>, value: u16) {
    data.extend(value.to_be_bytes());
}
fn text(data: &mut Vec<u8>, value: &str) {
    data.push(1);
    word(data, value.len().try_into().unwrap());
    data.extend(value.as_bytes());
}
fn main() -> io::Result<()> {
    let dir = PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    let path = dir.join(format!("{}.class", api::SERVER));
    std::fs::create_dir_all(path.parent().unwrap())?;
    let mut out = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52];
    word(&mut out, 10 + 2 * api::METHODS.len() as u16);
    for (index, name) in [
        (1, api::SERVER),
        (3, "java/lang/Object"),
        (5, "java/lang/AutoCloseable"),
        (7, "java/io/IOException"),
    ] {
        text(&mut out, name);
        out.push(7);
        word(&mut out, index);
    }
    text(&mut out, "Exceptions");
    for &(name, desc) in api::METHODS {
        text(&mut out, name);
        text(&mut out, desc);
    }
    for n in [0x31, 2, 4, 1, 6, 0, api::METHODS.len() as u16] {
        word(&mut out, n);
    }
    for (i, &(name, _)) in api::METHODS.iter().enumerate() {
        let key = 10 + i as u16 * 2;
        let throws = name != "getPort";
        for n in [1, key, key + 1, u16::from(throws)] {
            word(&mut out, n);
        }
        if throws {
            for n in [9, 0, 4, 1, 8] {
                word(&mut out, n);
            }
        }
    }
    word(&mut out, 0);
    std::fs::File::create(path)?.write_all(&out)
}
