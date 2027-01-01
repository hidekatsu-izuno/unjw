//! JDesktopPane walks through intermediate containers for getAllFrames,
//! but keyboard traversal only visits direct frame or desktop icon children.
pub enum Child<T> {
    Frame(T),
    Container(T),
    Other,
}

pub trait Hierarchy {
    type Node: Copy;
    type Error;
    fn count(&mut self, parent: Self::Node) -> Result<i32, Self::Error>;
    fn child(&mut self, parent: Self::Node, index: i32) -> Result<Child<Self::Node>, Self::Error>;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn layer(&mut self, frame: Self::Node) -> Result<i32, Self::Error>;
}

pub enum Order {
    All,
    Layer(i32),
    Traversal,
}

pub fn collect<H: Hierarchy>(
    h: &mut H,
    pane: H::Node,
    order: Order,
) -> Result<Vec<H::Node>, H::Error> {
    let traversal = matches!(order, Order::Traversal);
    let mut out = Vec::new();
    let mut pending = vec![(pane, 0, h.count(pane)?)];
    'walk: while let Some((parent, i, n)) = pending.pop() {
        if i >= n {
            continue;
        }
        pending.push((parent, i + 1, n));
        let frame = match h.child(parent, i)? {
            Child::Frame(f) => f,
            Child::Container(c) if !traversal => {
                pending.push((c, 0, h.count(c)?));
                continue;
            }
            _ => continue,
        };
        if !traversal {
            for (_, other) in &out {
                if h.same(*other, frame)? {
                    continue 'walk;
                }
            }
        }
        let z = match order {
            Order::All => 0,
            Order::Layer(z) if h.layer(frame)? != z => continue,
            Order::Layer(z) => z,
            Order::Traversal => h.layer(frame)?,
        };
        out.push((z, frame));
    }
    if traversal {
        out.sort_by_key(|(z, _)| std::cmp::Reverse(*z));
    }
    Ok(out.into_iter().map(|(_, frame)| frame).collect())
}

pub fn next_index(n: usize, selected: Option<usize>, forward: bool) -> Option<usize> {
    match selected {
        None => (n > 0).then_some(0),
        Some(i) if n < 2 || i >= n => None,
        Some(i) if forward => Some(if i + 1 == n { 0 } else { i + 1 }),
        Some(i) => Some(if i == 0 { n - 1 } else { i - 1 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Pane;
    impl Hierarchy for Pane {
        type Node = i32;
        type Error = ();
        fn count(&mut self, id: i32) -> Result<i32, ()> {
            Ok(if id == 0 { 4 } else { 2 })
        }
        fn child(&mut self, id: i32, i: i32) -> Result<Child<i32>, ()> {
            Ok(match (id, i) {
                (0, 0) => Child::Frame(1),
                (0, 1) => Child::Container(2),
                (0, 2) => Child::Frame(3),
                (0, 3) => Child::Frame(4),
                (2, 0) => Child::Frame(5),
                (2, 1) => Child::Frame(1),
                _ => Child::Other,
            })
        }
        fn same(&mut self, a: i32, b: i32) -> Result<bool, ()> {
            Ok(a == b)
        }
        fn layer(&mut self, f: i32) -> Result<i32, ()> {
            Ok(if f == 1 { 0 } else { 100 })
        }
    }
    #[test]
    fn recursive_order_and_direct_order() {
        assert_eq!(collect(&mut Pane, 0, Order::All).unwrap(), [1, 5, 3, 4]);
        assert_eq!(collect(&mut Pane, 0, Order::Layer(100)).unwrap(), [5, 3, 4]);
        assert_eq!(collect(&mut Pane, 0, Order::Traversal).unwrap(), [3, 4, 1]);
        assert_eq!(next_index(3, Some(2), true), Some(0));
        assert_eq!(next_index(3, Some(0), false), Some(2));
        assert_eq!(next_index(1, Some(0), true), None);
        assert_eq!(next_index(0, None, false), None);
    }
}
