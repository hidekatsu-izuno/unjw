//! Depth-first element traversal. A stack entry remembers the last child
//! completed at that level. Looking backwards does not move the cursor.
pub trait Elements {
    type Node: Copy;
    type Error;
    fn count(&mut self, node: Self::Node) -> Result<i32, Self::Error>;
    fn child(&mut self, node: Self::Node, index: i32) -> Result<Self::Node, Self::Error>;
    fn leaf(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Step {
    First,
    Current,
    Next,
    Previous,
}
pub fn step<H: Elements>(
    host: &mut H,
    root: H::Node,
    stack: &mut Vec<(H::Node, i32)>,
    action: Step,
) -> Result<Option<H::Node>, H::Error> {
    use Step::*;
    if action == First {
        stack.clear();
        if host.count(root)? != 0 {
            stack.push((root, -1));
        }
        return Ok(Some(root));
    }
    while let Some(&(node, index)) = stack.last() {
        match action {
            First => unreachable!(),
            Current => {
                return Ok(Some(if index < 0 {
                    node
                } else {
                    host.child(node, index)?
                }));
            }
            Previous => {
                let (parent, i) = if index < 0 {
                    if stack.len() < 2 {
                        return Ok(None);
                    }
                    stack[stack.len() - 2]
                } else {
                    (node, index - 1)
                };
                if i < 0 {
                    return Ok(Some(parent));
                }
                let mut child = host.child(parent, i)?;
                while !host.leaf(child)? {
                    let n = host.count(child)?;
                    if n == 0 {
                        break;
                    }
                    child = host.child(child, n - 1)?;
                }
                return Ok(Some(child));
            }
            Next => {
                if index + 1 < host.count(node)? {
                    let child = host.child(node, index + 1)?;
                    if host.leaf(child)? {
                        stack.last_mut().unwrap().1 += 1;
                    } else {
                        stack.push((child, -1));
                    }
                    return Ok(Some(child));
                }
                stack.pop();
                if let Some((_, i)) = stack.last_mut() {
                    *i += 1;
                }
            }
        }
    }
    Ok(None)
}
#[test]
fn previous_descends_the_previous_branch_without_consuming_it() {
    struct Tree;
    impl Elements for Tree {
        type Node = usize;
        type Error = ();
        fn count(&mut self, n: usize) -> Result<i32, ()> {
            Ok([2, 2, 0, 0, 0][n])
        }
        fn child(&mut self, n: usize, i: i32) -> Result<usize, ()> {
            Ok([[1, 4], [2, 3]][n][i as usize])
        }
        fn leaf(&mut self, n: usize) -> Result<bool, ()> {
            Ok(n >= 2)
        }
    }
    let mut path = vec![];
    use Step::*;
    for (op, result, depth) in [
        (First, Some(0), 1),
        (Next, Some(1), 2),
        (Previous, Some(0), 2),
        (Next, Some(2), 2),
        (Next, Some(3), 2),
        (Next, Some(4), 1),
        (Previous, Some(3), 1),
        (Current, Some(4), 1),
        (Next, None, 0),
    ] {
        assert_eq!(step(&mut Tree, 0, &mut path, op), Ok(result));
        assert_eq!(path.len(), depth);
    }
}
