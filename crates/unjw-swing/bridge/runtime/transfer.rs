mod basic;
mod list;
pub(super) use basic::table;
pub(super) use list::list;
use unjw_swing::transfer::TransferHandler;
pub(super) fn allowed(action: i32, supported: i32) -> i32 {
    i32::from(TransferHandler::allows_clipboard(action, supported))
}
