use std::sync::OnceLock;

use crate::{
    java::{classfile::{FINAL, Literal, Number, PUBLIC, STATIC}, data_index::Directory},
    wasm::archive_runtime::filesystem::{PATH_SEPARATOR, SEPARATOR},
};

use crate::wasm::bytecode::exceptions::Builtin;

pub(in crate::wasm::bytecode) struct Field {
    pub name: &'static str,
    pub descriptor: &'static str,
    pub access: u16,
    pub value: Literal,
}

const DATA: Directory<'static> = Directory::new(include_bytes!(concat!(env!("OUT_DIR"), "/constants.bin")));
const CLASSES: Directory<'static> = Directory::new(DATA.get(0));
const NAMES: Directory<'static> = Directory::new(DATA.get(1));
const DESCRIPTORS: Directory<'static> = Directory::new(DATA.get(2));
const VALUES: Directory<'static> = Directory::new(DATA.get(3));
const GROUPS: Directory<'static> = Directory::new(DATA.get(4));

fn fields(class: usize, version: usize) -> Box<[Field]> {
    // name:u16, descriptor:u8, access:u16, value:u16, releases:u8
    let rows = GROUPS.get(class);
    let (rows, []) = rows.as_chunks::<8>() else {
        panic!("misaligned constant records");
    };
    rows.iter()
        .filter(|row| row[7] & (1 << version) != 0)
        .map(|row| {
            let id = |i: usize| u16::from_le_bytes([row[i], row[i + 1]]);
            let descriptor = DESCRIPTORS.text(row[2] as usize);
            let bits = VALUES.get(id(5) as usize);
            let value = match descriptor {
                "Ljava/lang/String;" => Literal::String(
                    bits.as_chunks::<2>()
                        .0
                        .iter()
                        .copied()
                        .map(u16::from_be_bytes)
                        .collect(),
                ),
                "J" => Literal::Number(Number::Long(i64::from_be_bytes(bits.try_into().unwrap()))),
                "F" => Literal::Number(Number::Float(u32::from_be_bytes(bits.try_into().unwrap()))),
                "D" => {
                    Literal::Number(Number::Double(u64::from_be_bytes(bits.try_into().unwrap())))
                }
                _ => Literal::Number(Number::Int(i32::from_be_bytes(bits.try_into().unwrap()))),
            };
            Field {
                name: NAMES.text(id(0) as usize),
                descriptor,
                access: id(3),
                value,
            }
        })
        .collect()
}

pub(super) fn compile_time(class: &str, release: u16) -> &'static [Field] {
    use crate::java::JavaVersion;
    type Cache = Box<[OnceLock<Box<[Field]>>]>;
    static TABLES: [OnceLock<Cache>; JavaVersion::ALL.len()] =
        [const { OnceLock::new() }; JavaVersion::ALL.len()];
    // Linking consecutive references to the same class need not repeat the
    // binary search. Only retain slices from the static dictionaries/cache.
    type Hit = (&'static [u8], u16, &'static [Field]);
    thread_local! {
        static LAST: std::cell::Cell<Option<Hit>> = const { std::cell::Cell::new(None) };
    }
    if let Some((key, cached_release, fields)) = LAST.get()
        && cached_release == release
        && key == class.as_bytes()
    {
        return fields;
    }
    let Some(version) = JavaVersion::release_index(release) else {
        return &[];
    };
    let Some(index) = CLASSES.find(class) else {
        return &[];
    };
    let cache =
        TABLES[version].get_or_init(|| (0..CLASSES.len()).map(|_| OnceLock::new()).collect());
    let fields = cache[index].get_or_init(|| fields(index, version));
    LAST.set(Some((CLASSES.get(index), release, fields)));
    fields
}

#[cfg(test)]
mod tests;

pub(super) fn runtime(builtin: Builtin) -> &'static [Field] {
    use super::super::documents::{
        Class, GENERATOR_PRETTY_PRINTING, JSON_KEY_STRATEGY, JSON_PROVIDER_PROPERTY,
    };

    if builtin.name() == "jakarta/nosql/DiscriminatorColumn" {
        static DISCRIMINATOR: OnceLock<[Field; 1]> = OnceLock::new();
        return DISCRIMINATOR.get_or_init(|| [Field {
            name: "DEFAULT_DISCRIMINATOR_COLUMN",
            descriptor: "Ljava/lang/String;",
            access: PUBLIC | STATIC | FINAL,
            value: Literal::String("dtype".encode_utf16().collect()),
        }]);
    }
    if builtin.name() == "jakarta/websocket/HandshakeResponse" {
        static ACCEPT: OnceLock<[Field; 1]> = OnceLock::new();
        return ACCEPT.get_or_init(|| [Field {
            name: "SEC_WEBSOCKET_ACCEPT",
            descriptor: "Ljava/lang/String;",
            access: PUBLIC | STATIC | FINAL,
            value: Literal::String("Sec-WebSocket-Accept".encode_utf16().collect()),
        }]);
    }
    if builtin.name() == "jakarta/websocket/server/HandshakeRequest" {
        static HEADERS: OnceLock<[Field; 4]> = OnceLock::new();
        return HEADERS.get_or_init(|| {
            [
                ("SEC_WEBSOCKET_KEY", "Sec-WebSocket-Key"),
                ("SEC_WEBSOCKET_PROTOCOL", "Sec-WebSocket-Protocol"),
                ("SEC_WEBSOCKET_VERSION", "Sec-WebSocket-Version"),
                ("SEC_WEBSOCKET_EXTENSIONS", "Sec-WebSocket-Extensions"),
            ]
            .map(|(name, text)| Field {
                name,
                descriptor: "Ljava/lang/String;",
                access: PUBLIC | STATIC | FINAL,
                value: Literal::String(text.encode_utf16().collect()),
            })
        });
    }
    static GENERATOR: OnceLock<[Field; 1]> = OnceLock::new();
    static JSON_CONFIG: OnceLock<[Field; 1]> = OnceLock::new();
    static JSON_PROVIDER: OnceLock<[Field; 1]> = OnceLock::new();
    let document_constant = match builtin {
        Builtin::Document(Class::Generator) => {
            Some((&GENERATOR, "PRETTY_PRINTING", GENERATOR_PRETTY_PRINTING))
        }
        Builtin::Document(Class::JsonConfig) => {
            Some((&JSON_CONFIG, "KEY_STRATEGY", JSON_KEY_STRATEGY))
        }
        Builtin::Document(Class::JsonProvider) => Some((
            &JSON_PROVIDER,
            "JSONP_PROVIDER_FACTORY",
            JSON_PROVIDER_PROPERTY,
        )),
        _ => None,
    };
    if let Some((field, name, value)) = document_constant {
        return field.get_or_init(|| {
            [Field {
                name,
                descriptor: "Ljava/lang/String;",
                access: PUBLIC | STATIC | FINAL,
                value: Literal::String(value.encode_utf16().collect()),
            }]
        });
    }
    if builtin == Builtin::Unsupported(super::super::unsupported::Class::Unsafe) {
        // Guest offsets follow the reference 64-bit VM with compressed oops.
        // They are never host pointers or offsets into a Wasmtime object.
        static LAYOUT: OnceLock<[Field; 20]> = OnceLock::new();
        return LAYOUT.get_or_init(|| {
            [
                ("INVALID_FIELD_OFFSET", -1),
                ("ARRAY_BOOLEAN_BASE_OFFSET", 16),
                ("ARRAY_BYTE_BASE_OFFSET", 16),
                ("ARRAY_SHORT_BASE_OFFSET", 16),
                ("ARRAY_CHAR_BASE_OFFSET", 16),
                ("ARRAY_INT_BASE_OFFSET", 16),
                ("ARRAY_LONG_BASE_OFFSET", 16),
                ("ARRAY_FLOAT_BASE_OFFSET", 16),
                ("ARRAY_DOUBLE_BASE_OFFSET", 16),
                ("ARRAY_OBJECT_BASE_OFFSET", 16),
                ("ARRAY_BOOLEAN_INDEX_SCALE", 1),
                ("ARRAY_BYTE_INDEX_SCALE", 1),
                ("ARRAY_SHORT_INDEX_SCALE", 2),
                ("ARRAY_CHAR_INDEX_SCALE", 2),
                ("ARRAY_INT_INDEX_SCALE", 4),
                ("ARRAY_LONG_INDEX_SCALE", 8),
                ("ARRAY_FLOAT_INDEX_SCALE", 4),
                ("ARRAY_DOUBLE_INDEX_SCALE", 8),
                ("ARRAY_OBJECT_INDEX_SCALE", 4),
                ("ADDRESS_SIZE", 8),
            ]
            .map(|(name, value)| Field {
                name,
                descriptor: "I",
                access: PUBLIC | STATIC | FINAL,
                value: Literal::Number(Number::Int(value)),
            })
        });
    }
    if builtin != Builtin::File {
        return &[];
    }
    // File reads these values from the filesystem implementation at runtime.
    static SEPARATORS: OnceLock<[Field; 4]> = OnceLock::new();
    SEPARATORS.get_or_init(|| {
        let access = PUBLIC | STATIC | FINAL;
        [
            Field {
                name: "separator",
                descriptor: "Ljava/lang/String;",
                access,
                value: Literal::String(vec![SEPARATOR]),
            },
            Field {
                name: "separatorChar",
                descriptor: "C",
                access,
                value: Literal::Number(Number::Int(i32::from(SEPARATOR))),
            },
            Field {
                name: "pathSeparator",
                descriptor: "Ljava/lang/String;",
                access,
                value: Literal::String(vec![PATH_SEPARATOR]),
            },
            Field {
                name: "pathSeparatorChar",
                descriptor: "C",
                access,
                value: Literal::Number(Number::Int(i32::from(PATH_SEPARATOR))),
            },
        ]
    })
}
