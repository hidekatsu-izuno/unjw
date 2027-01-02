//! Resolve attribute-set QNames at stylesheet compilation. Forward references
//! and multiple declarations of one expanded name share a single slot.
use super::*;

pub(super) type Index = HashMap<String, usize>;

pub(super) fn name(tree: &Tree, id: Id) -> Option<String> {
    pattern::expanded(tree, id, &attr(tree, id, "name")?, false)
}

pub(super) fn index(tree: &Tree, declarations: &[(Id, usize)]) -> Option<Index> {
    let mut index = Index::new();
    for id in declarations
        .iter()
        .map(|&(id, _)| id)
        .filter(|&id| instruction(tree, id) == Some("attribute-set"))
    {
        let slot = index.len();
        index.entry(name(tree, id)?).or_insert(slot);
    }
    Some(index)
}

pub(super) fn uses(tree: &Tree, id: Id, names: &str, index: &Index) -> Option<Instruction> {
    let slots = names
        .split_ascii_whitespace()
        .map(|name| {
            let key = pattern::expanded(tree, id, name, false)?;
            index.get(&key).copied()
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Instruction::Sets(slots))
}

// Validate the graph without expanding all transitive uses. Each set's
// instructions are stored just once, including in a diamond-shaped graph.
pub(super) fn validate(sets: &[Vec<Instruction>]) -> Option<()> {
    fn visit(i: usize, sets: &[Vec<Instruction>], state: &mut [u8], depth: usize) -> Option<()> {
        if depth > 64 || state[i] == 1 {
            return None;
        }
        if state[i] == 2 {
            return Some(());
        }
        state[i] = 1;
        for op in &sets[i] {
            match op {
                Instruction::Sets(links) => {
                    for &slot in links {
                        visit(slot, sets, state, depth + 1)?;
                    }
                }
                Instruction::Construct {
                    attribute: true, ..
                } => (),
                _ => return None,
            }
        }
        state[i] = 2;
        Some(())
    }
    let mut state = vec![0; sets.len()];
    for i in 0..sets.len() {
        visit(i, sets, &mut state, 0)?;
    }
    Some(())
}
