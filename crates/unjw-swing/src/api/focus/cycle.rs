//! Enumerate only child cycles owned by this policy. Nested providers keep
//! their own traversal order and are asked to continue before their parent.
pub const COUNT: i32 = 0;
pub const KIND: i32 = 1;
pub const ACCEPT: i32 = 2;
pub const SHOWING: i32 = 3;
pub const PARENT: i32 = -1;
pub const DEFAULT_ITEM: i32 = -2;
pub const LAST: i32 = -3;
pub const ROOT: i32 = 1;
pub const PROVIDER: i32 = 2;
pub const BOUNDARY: i32 = 3;

pub trait Tree {
    type Node: Copy;
    type Error;
    fn same(&self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn state(&mut self, a: Self::Node, key: i32) -> Result<i32, Self::Error>;
    fn child(&mut self, a: Self::Node, index: i32) -> Result<Option<Self::Node>, Self::Error>;
    fn compare(&mut self, a: Self::Node, b: Self::Node) -> Result<i32, Self::Error>;
    fn step(
        &mut self,
        provider: Self::Node,
        a: Self::Node,
        reverse: bool,
    ) -> Result<Option<Self::Node>, Self::Error>;
    fn down(
        &mut self,
        a: Self::Node,
        reverse: bool,
        implicit: bool,
    ) -> Result<Option<Self::Node>, Self::Error> {
        match self.state(a, KIND)? {
            ROOT if implicit => self.child(a, DEFAULT_ITEM),
            PROVIDER => self.child(a, if reverse { LAST } else { DEFAULT_ITEM }),
            _ => Ok(None),
        }
    }
}

// The layout comparator groups positions within a tolerance, which makes its
// ordering non-transitive. Swing's merge order is observable in such rows.
fn sort<T: Tree>(
    tree: &mut T,
    nodes: &mut [T::Node],
    scratch: &mut [T::Node],
) -> Result<(), T::Error> {
    if nodes.len() < 7 {
        for i in 1..nodes.len() {
            let mut j = i;
            while j > 0 && tree.compare(nodes[j - 1], nodes[j])? > 0 {
                nodes.swap(j - 1, j);
                j -= 1;
            }
        }
        return Ok(());
    }
    let mid = nodes.len() / 2;
    sort(tree, &mut nodes[..mid], &mut scratch[..mid])?;
    sort(tree, &mut nodes[mid..], &mut scratch[mid..])?;
    if tree.compare(nodes[mid - 1], nodes[mid])? <= 0 {
        return Ok(());
    }
    scratch.copy_from_slice(nodes);
    let (mut left, mut right) = (0, mid);
    for node in nodes {
        if right >= scratch.len() || left < mid && tree.compare(scratch[left], scratch[right])? <= 0
        {
            *node = scratch[left];
            left += 1;
        } else {
            *node = scratch[right];
            right += 1;
        }
    }
    Ok(())
}

pub fn traverse<T: Tree>(
    tree: &mut T,
    root: T::Node,
    mut current: Option<T::Node>,
    reverse: bool,
    implicit: bool,
) -> Result<Option<T::Node>, T::Error> {
    if let Some(from) = current {
        if !reverse && let Some(dest) = tree.down(from, false, implicit)? {
            return Ok(Some(dest));
        }
        let mut parent = tree.child(from, PARENT)?;
        let mut provider = None;
        while let Some(cont) = parent {
            if tree.same(cont, root)? {
                break;
            }
            if tree.state(cont, KIND)? == PROVIDER {
                provider = Some(cont);
            }
            parent = tree.child(cont, PARENT)?;
        }
        if parent.is_some()
            && let Some(cont) = provider
        {
            if let Some(next) = tree.step(cont, from, reverse)? {
                return Ok(Some(next));
            }
            if reverse && tree.state(cont, ACCEPT)? != 0 {
                return Ok(Some(cont));
            }
            current = Some(cont);
        }
    }
    if tree.state(root, SHOWING)? == 0 {
        return if current.is_some() {
            tree.step(root, root, reverse)
        } else {
            Ok(None)
        };
    }
    let mut nodes = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if !tree.same(node, root)? && tree.state(node, KIND)? != 0 {
            nodes.push(node);
            continue;
        }
        let count = tree.state(node, COUNT)?;
        if count < 0 {
            continue;
        }
        nodes.push(node);
        for i in (0..count).rev() {
            if let Some(child) = tree.child(node, i)? {
                pending.push(child);
            }
        }
    }
    let mut scratch = nodes.clone();
    sort(tree, &mut nodes, &mut scratch)?;
    let mut pos = None;
    if let Some(from) = current {
        let (mut low, mut high) = (0, nodes.len());
        while low < high {
            let mid = (low + high - 1) / 2;
            match tree.compare(nodes[mid], from)?.cmp(&0) {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => {
                    pos = Some(mid);
                    break;
                }
            }
        }
        if pos.is_none() {
            for (i, &node) in nodes.iter().enumerate() {
                if tree.same(node, from)? {
                    pos = Some(i);
                    break;
                }
            }
        }
    }
    if current.is_some() && pos.is_none() {
        return tree.step(root, root, reverse);
    }
    if reverse {
        nodes.reverse();
        pos = pos.map(|i| nodes.len() - 1 - i);
    }
    for &node in nodes.iter().skip(pos.map_or(0, |i| i + 1)) {
        let root_node = tree.same(root, node)?;
        if reverse
            && pos.is_some()
            && !root_node
            && let Some(next) = tree.down(node, true, implicit)?
        {
            return Ok(Some(next));
        }
        if tree.state(node, ACCEPT)? != 0 {
            return Ok(Some(node));
        }
        if !root_node
            && (!reverse || pos.is_none())
            && let Some(next) = tree.down(node, reverse, !reverse && implicit)?
        {
            return Ok(Some(next));
        }
    }
    if pos.is_some() && tree.state(root, KIND)? == ROOT {
        return tree.step(root, root, reverse);
    }
    Ok(None)
}
