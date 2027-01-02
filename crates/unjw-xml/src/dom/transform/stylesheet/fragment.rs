//! XSLT result tree fragments have value semantics. A variable captures its
//! constructed content once. Only copy-of needs to duplicate the nodes.
use super::*;
use std::sync::OnceLock;

pub(super) struct Fragment {
    tree: Tree,
    root: Id,
    text: OnceLock<String>,
}

impl Fragment {
    pub(super) fn text(&self) -> &str {
        self.text.get_or_init(|| {
            String::from_utf16_lossy(&self.tree.text(self.root).unwrap_or_default())
        })
    }

    pub(super) fn append(&self, output: &mut Tree, parent: Id) {
        for child in self.tree.children(self.root) {
            let copy = output.copy_subtree_from(&self.tree, child);
            output.insert(parent, copy, None);
        }
    }
}

pub(super) enum Initializer {
    Value(Select),
    Content(Vec<Instruction>),
}

impl Initializer {
    pub(super) fn needs_source(&self) -> bool {
        matches!(self,Self::Content(ops) if copies_nodes(ops))
    }

    pub(super) fn binding(&self, run: &mut Run, c: Context, depth: usize) -> Option<Binding> {
        match self {
            Self::Value(expr) => expr.binding(run, c),
            Self::Content(ops) => {
                let output = std::mem::replace(&mut run.output, Tree::new());
                let root = run.output.add(Kind::Fragment);
                let result = run.execute(ops, c, root, depth + 1);
                let tree = std::mem::replace(&mut run.output, output);
                result?;
                Some(Binding::Fragment(Arc::new(Fragment {
                    tree,
                    root,
                    text: OnceLock::new(),
                })))
            }
        }
    }
}
