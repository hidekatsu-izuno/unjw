//! JTree.DynamicUtilTreeNode enumerates the input once, when the node is opened.
#[derive(Clone, Copy)]
#[repr(i32)]
pub enum Source {
    Array = 1,
    Vector = 2,
    Table = 3,
}
pub trait Children {
    type Value: Copy;
    type Error;
    fn len(&mut self, source: Source) -> Result<i32, Self::Error>;
    fn at(&mut self, source: Source, index: i32) -> Result<Self::Value, Self::Error>;
    fn keys(&mut self) -> Result<Self::Value, Self::Error>;
    fn has_more(&mut self, keys: Self::Value) -> Result<bool, Self::Error>;
    fn next_key(&mut self, keys: Self::Value) -> Result<Self::Value, Self::Error>;
    fn get(&mut self, key: Self::Value) -> Result<Self::Value, Self::Error>;
    fn add(&mut self, label: Self::Value, children: Self::Value) -> Result<(), Self::Error>;
}
pub fn create<C: Children>(nodes: &mut C, kind: i32) -> Result<(), C::Error> {
    if kind == Source::Table as i32 {
        let keys = nodes.keys()?;
        while nodes.has_more(keys)? {
            let key = nodes.next_key(keys)?;
            let children = nodes.get(key)?;
            nodes.add(key, children)?;
        }
    } else {
        let source = match kind {
            1 => Source::Array,
            2 => Source::Vector,
            _ => return Ok(()),
        };
        for i in 0..nodes.len(source)? {
            let label = nodes.at(source, i)?;
            let children = if matches!(source, Source::Vector) {
                nodes.at(source, i)?
            } else {
                label
            };
            nodes.add(label, children)?;
        }
    }
    Ok(())
}
