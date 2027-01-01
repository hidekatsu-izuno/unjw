//! Diagnostic traversal uses the same measured springs as a layout pass.
use super::*;
use std::fmt::Write;

impl GroupLayout {
    /// Each spring gets a stable path identifier within the tree instead of
    /// exposing the address of a temporary Rust measurement.
    pub fn description(
        &self,
        names: &[Option<String>],
        available: Option<[i32; 2]>,
    ) -> Result<String, LayoutError> {
        let mut output = String::new();
        for (axis, label) in ["HORIZONTAL", "\nVERTICAL"].into_iter().enumerate() {
            let group = self.axis(axis == 1)?;
            writeln!(&mut output, "{label}").unwrap();
            let size = available.map(|a| a[axis]);
            let inner = size.map(|s| s.clamp(group.sizes[0], group.sizes[2]));
            let mut positions = BTreeMap::new();
            if let Some(span) = inner {
                group.allocate(0, span, &mut positions)?;
            }
            let mut dump = Dump {
                names,
                output: &mut output,
                positions,
                serial: axis << 24,
            };
            if group.children.iter().any(|child| {
                matches!(
                    child.gap_origin,
                    Some(GapOrigin::Container { wrapper: true, .. })
                )
            }) {
                dump.visit(&group, 1, size);
                continue;
            }
            dump.line(
                "SequentialGroup",
                1,
                None,
                None,
                group.sizes,
                size.unwrap_or(0),
                "",
            );
            dump.visit(&group, 2, inner);
        }
        Ok(output)
    }
}
struct Dump<'a> {
    names: &'a [Option<String>],
    positions: BTreeMap<usize, (i32, i32)>,
    serial: usize,
    output: &'a mut String,
}
impl Dump<'_> {
    fn line(
        &mut self,
        kind: &str,
        depth: usize,
        id: Option<usize>,
        align: Option<Alignment>,
        sizes: [i32; 3],
        size: i32,
        padding: &str,
    ) {
        self.serial += 1;
        let align = align.map_or_else(|| "null".into(), |a| format!("{a:?}").to_uppercase());
        let mut prefix = String::new();
        if let Some(id) = id {
            if let Some(Some(name)) = self.names.get(id) {
                prefix = format!("name={name}, ");
            } else {
                prefix = format!("{} ", self.positions.get(&id).map_or(0, |p| p.0));
            }
        }
        let [min, pref, max] = sizes;
        writeln!(self.output,"{}javax.swing.GroupLayout${kind} {:x} {prefix}, size={size}, alignment={align} prefs=[{min} {pref} {max}{padding}]","  ".repeat(depth),self.serial).unwrap();
    }
    fn visit(&mut self, m: &Measured, depth: usize, span: Option<i32>) {
        let mut padding = String::new();
        let name = |id: usize| {
            self.names
                .get(id)
                .and_then(Option::as_deref)
                .unwrap_or("null")
        };
        let kind = if let Some(origin) = &m.gap_origin {
            match origin {
                GapOrigin::Preferred => "PreferredGapSpring",
                GapOrigin::Automatic { user, pairs } => {
                    let matches = if pairs.is_empty() {
                        String::new()
                    } else {
                        format!(
                            "[{}]",
                            pairs
                                .iter()
                                .map(|&(a, b)| format!("[{}-{}]", name(a), name(b)))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    };
                    padding = format!(", userCreated={user}, matches={matches}");
                    "AutoPreferredGapSpring"
                }
                GapOrigin::Container {
                    leading,
                    components,
                    ..
                } => {
                    let edge = if *leading { "leading" } else { "trailing" };
                    let matches = components
                        .iter()
                        .map(|id| format!("javax.swing.GroupLayout$ComponentSpring@{:x}", id + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    padding = format!(", userCreated=true, matches={edge}: [{matches}]");
                    "ContainerAutoPreferredGapSpring"
                }
            }
        } else if m.id.is_some() {
            "ComponentSpring"
        } else if m.parallel == Some(Alignment::Baseline) {
            "BaselineGroup"
        } else if m.parallel.is_some() {
            "ParallelGroup"
        } else if m.gap {
            "GapSpring"
        } else {
            "SequentialGroup"
        };
        let actual =
            m.id.and_then(|id| self.positions.get(&id).map(|p| p.1))
                .or(span);
        self.line(
            kind,
            depth,
            m.id,
            m.alignment,
            m.sizes,
            actual.unwrap_or(0),
            &padding,
        );
        let spans = span
            .filter(|_| m.parallel.is_none())
            .map(|s| m.distribute(s));
        for (i, child) in m.children.iter().enumerate() {
            let size = span.map(|s| {
                spans
                    .as_ref()
                    .map_or_else(|| s.clamp(child.sizes[0], child.sizes[2]), |seq| seq[i])
            });
            self.visit(child, depth + 1, size);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_include_both_axes_and_component_names() {
        let mut g = GroupLayout::new(
            Group::Sequential(vec![Group::fixed_gap(3), Group::Component(0)]),
            Group::parallel(Alignment::Leading, vec![Group::Component(0)]),
        );
        g.children.insert(
            0,
            LayoutChild::new(
                Dimension::new(2, 1),
                Dimension::new(5, 4),
                Dimension::new(8, 7),
            ),
        );
        let t = g
            .description(&[Some("child".into())], Some([10, 6]))
            .unwrap();
        assert!(t.starts_with("HORIZONTAL\n  javax.swing.GroupLayout$SequentialGroup"));
        assert!(t.contains("name=child, , size=7, alignment=null prefs=[2 5 8]"));
        assert!(t.contains("\n\nVERTICAL\n"));
        assert!(t.contains("name=child, , size=6, alignment=null prefs=[1 4 7]"));
    }
}
