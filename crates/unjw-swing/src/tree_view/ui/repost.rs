//! MouseInputHandler retains its destination for a drag only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Repost {
    Press,
    Track,
    Release,
    Leave,
    Detach,
    Ignore,
}
pub fn repost(method: &str) -> Repost {
    use Repost::*;
    match method {
        "<init>" => Press,
        "mouseDragged" | "mouseClicked" => Track,
        "mouseReleased" => Release,
        "mouseEntered" | "mouseExited" => Leave,
        "mouseMoved" => Detach,
        _ => Ignore,
    }
}
