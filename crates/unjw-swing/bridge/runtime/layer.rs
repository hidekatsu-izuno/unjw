pub(super) fn event(id: i32) -> i64 {
    unjw_swing::layer::LayerEvent {
        id,
        source: 0,
        consumed: false,
    }
    .mask() as i64
}
