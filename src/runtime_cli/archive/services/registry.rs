//! Native host selection. Group ordinals are internal to a single build.
use unjw_host_abi::Import;

pub struct Contract {
    pub provides: &'static [Import],
    pub requires: &'static [Import],
    pub command: &'static [Import],
}

/// Fill the ordered registration bitmap and report whether the command
/// environment is needed for an inherited resource.
pub fn resolve(
    entries: &[&Contract],
    imports: &std::collections::HashSet<(&str, &str)>,
    slots: &mut [u8],
) -> bool {
    use unjw_host_abi::MODULE;
    assert_eq!(slots.len(), entries.len());
    slots.fill(0);
    let mut command = false;
    let mut pending = Vec::new();
    for (slot, group) in entries.iter().enumerate() {
        for &id in group.provides {
            if id.names().any(|name| imports.contains(&(MODULE, name))) {
                command |= group.command.contains(&id);
                if slots[slot] == 0 {
                    slots[slot] = 1;
                    pending.extend_from_slice(group.requires);
                }
            }
        }
    }
    while let Some(id) = pending.pop() {
        let slot = entries
            .iter()
            .position(|group| group.provides.contains(&id))
            .expect("missing service prerequisite");
        let group = entries[slot];
        command |= group.command.contains(&id);
        if slots[slot] == 0 {
            slots[slot] = 1;
            pending.extend_from_slice(group.requires);
        }
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use unjw_host_abi::MODULE;

    #[test]
    fn prerequisites_are_transitive_and_cycles_terminate() {
        use Import::*;
        let entries = [
            &Contract {
                provides: &[SystemInputRead],
                requires: &[],
                command: &[SystemInputRead],
            },
            &Contract {
                provides: &[ImageIccColor],
                requires: &[ImageIccData],
                command: &[],
            },
            &Contract {
                provides: &[ImageIccData],
                requires: &[SystemInputRead, ImageIccColor],
                command: &[],
            },
            &Contract {
                provides: &[ImageDecode],
                requires: &[],
                command: &[],
            },
        ];
        let mut slots = [0; 4];
        let imports = HashSet::from([(MODULE, ImageIccColor.name())]);
        assert!(resolve(&entries, &imports, &mut slots));
        assert_eq!(slots, [1, 1, 1, 0]);
        assert!(!resolve(&entries, &HashSet::new(), &mut slots));
        assert_eq!(slots, [0; 4]);
    }
}
