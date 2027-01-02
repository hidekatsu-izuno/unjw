//! Java character tables, charset conversion and locale-aware text comparison.
//! This layer has no archive, signature or network dependencies.
pub mod collation;
pub mod encoding;
pub mod identifier;
mod version;
pub use version::JavaVersion;

pub fn declaration_label(declaration: &[u8]) -> std::io::Result<Option<String>> {
    use fastxml::{Parser, event::XmlEvent};
    use std::io;

    let mut label = None;
    let mut scanned = false;
    let result = Parser::from_reader(declaration).for_each_event(|event| {
        if let XmlEvent::Declaration { encoding, .. } = event {
            label.clone_from(encoding);
            scanned = true;
            // End lookahead after fastxml has validated the declaration.
            return Err(io::Error::other("XML declaration scanned").into());
        }
        Ok(())
    });
    if !scanned {
        result.map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    }
    Ok(label)
}
