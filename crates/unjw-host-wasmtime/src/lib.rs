//! WasmGC array and Java string transfers shared by archive hosts.
//! The caller owns the root scope. Allocate results with the guest's
//! concrete array type, including its mutability.

mod array;
mod string;

pub use array::{GuestArray, GuestBytes, array, bytes_array, char_array, char_array_from_slice};
pub use string::{string, string_storage, units, utf16_storage, utf16_text};

#[cfg(test)]
mod tests;
