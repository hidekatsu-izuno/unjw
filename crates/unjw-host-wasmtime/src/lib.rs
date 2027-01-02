//! WasmGC array and Java string transfers shared by archive hosts.
//! The caller owns the root scope. Allocate results with the guest's
//! concrete array type, including its mutability.

pub mod object;
mod transfer;
pub use transfer::{
    Handle, Input, InputData, MutexExt, Object, append_chars, char_range, host_ref, host_ref_opt,
    read_string, take_bytes, zeroed,
};
mod array;
mod string;

pub use array::{GuestArray, GuestBytes, array, bytes_array, char_array, char_array_from_slice};
pub use string::{string, string_storage, units, utf16_storage, utf16_text};

#[cfg(test)]
mod tests;

mod document;
pub use document::*;

pub fn current_time_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).map_or_else(
        |before| -(before.duration().as_millis() as i64),
        |after| after.as_millis() as i64,
    )
}
pub mod fields;
