//! Stable multi-column sorting in the context of the original node list.
use super::*;
use unjw::java::collation::{self, Profile, Table};
use std::{cell::OnceCell, cmp::Ordering};

pub(super) struct Locale {
    pub release: i32,
    pub parts: [String; 4],
}

impl Locale {
    fn resolve(&self, tag: &str) -> [String; 4] {
        if tag.is_empty() {
            return self.parts.clone();
        }
        let mut fields = tag.splitn(3, '-');
        let language = fields.next().unwrap_or_default().to_ascii_lowercase();
        let country = fields.next().unwrap_or_default().to_ascii_uppercase();
        let variant = fields.next().unwrap_or_default().to_ascii_uppercase();
        [language, String::new(), country, variant]
    }
}

struct Sort {
    select: Select,
    kind: AttributeValue,
    order: AttributeValue,
    lang: AttributeValue,
    case_order: AttributeValue,
}

enum Column {
    Numbers(Vec<f64>),
    Text(Vec<Vec<u16>>),
    Case(CaseColumn),
}

impl Column {
    fn compare(&self, a: usize, b: usize) -> std::cmp::Ordering {
        match self {
            Self::Case(column) => column.compare(a, b),
            Self::Text(keys) => keys[a].cmp(&keys[b]),
            Self::Numbers(keys) => {
                let (x, y) = (keys[a], keys[b]);
                // XSLT places NaNs before every number in ascending order.
                x.partial_cmp(&y)
                    .unwrap_or_else(|| y.is_nan().cmp(&x.is_nan()))
            }
        }
    }
}

pub(super) struct Selection {
    select: Select,
    sorts: Vec<Sort>,
}

impl Selection {
    pub(super) fn compile(tree: &Tree, id: Id, select: Select) -> Option<Self> {
        let mut sorts = Vec::new();
        for child in children(tree, id).take_while(|&i| instruction(tree, i) == Some("sort")) {
            if children(tree, child).next().is_some() {
                return None;
            }
            let option = |name, default: &str| {
                AttributeValue::parse(
                    tree,
                    child,
                    attr(tree, child, name).as_deref().unwrap_or(default),
                )
            };
            sorts.push(Sort {
                select: Select::parse(
                    tree,
                    child,
                    &attr(tree, child, "select").unwrap_or_else(|| ".".into()),
                )?,
                kind: option("data-type", "text")?,
                order: option("order", "ascending")?,
                lang: option("lang", "")?,
                case_order: option("case-order", "")?,
            });
        }
        Some(Self { select, sorts })
    }

    pub(super) fn nodes(&self, run: &Run, c: Context) -> Option<Vec<XmlNode>> {
        let XPathResult::Nodes(nodes) = self.select.evaluate(run, c)? else {
            return None;
        };
        if self.sorts.is_empty() || nodes.len() < 2 {
            return Some(nodes);
        }
        let mut columns = Vec::with_capacity(self.sorts.len());
        for sort in &self.sorts {
            // Attributes use the caller context. The select expression uses
            // the unsorted position and size even on secondary columns.
            let option = |v: &AttributeValue| String::from_utf16(&v.render(run, c)?).ok();
            let descending = match option(&sort.order)?.as_str() {
                "ascending" => false,
                "descending" => true,
                _ => return None,
            };
            let values = nodes.iter().enumerate().map(|(i, node)| {
                sort.select.evaluate(
                    run,
                    Context {
                        node,
                        position: i + 1,
                        size: nodes.len(),
                    },
                )
            });
            let column = match option(&sort.kind)?.as_str() {
                "number" => Column::Numbers(
                    values
                        .map(|v| Some(v?.to_number()))
                        .collect::<Option<_>>()?,
                ),
                "text" => {
                    let parts = run.locale.resolve(&option(&sort.lang)?);
                    let data =
                        crate::runtime_cli::archive::collator::data(run.locale.release).ok()?;
                    let profile = data.profile(&parts);
                    let table = data.table(profile.table)?;
                    let preference = option(&sort.case_order)?;
                    if !preference.is_empty() {
                        let keys = values
                            .map(|v| {
                                let text: Vec<u16> = v?.to_string_value().encode_utf16().collect();
                                let key = collation::key(
                                    table,
                                    &text,
                                    profile.strength.min(1),
                                    profile.decomposition,
                                );
                                Some(CaseKey {
                                    text,
                                    key,
                                    elements: OnceCell::new(),
                                })
                            })
                            .collect::<Option<_>>()?;
                        Column::Case(CaseColumn {
                            keys,
                            table,
                            profile,
                            turkic: matches!(parts[0].as_str(), "tr" | "az"),
                            upper_first: preference == "upper-first",
                        })
                    } else {
                        let mut text = Vec::new();
                        Column::Text(
                            values
                                .map(|v| {
                                    text.clear();
                                    text.extend(v?.to_string_value().encode_utf16());
                                    Some(unjw::java::collation::key(
                                        table,
                                        &text,
                                        profile.strength,
                                        profile.decomposition,
                                    ))
                                })
                                .collect::<Option<_>>()?,
                        )
                    }
                }
                _ => return None,
            };
            columns.push((column, descending));
        }
        let mut indexed: Vec<_> = nodes.into_iter().enumerate().collect();
        indexed.sort_by(|(a, _), (b, _)| {
            for (column, descending) in &columns {
                let order = column.compare(*a, *b);
                if !order.is_eq() {
                    return if *descending { order.reverse() } else { order };
                }
            }
            std::cmp::Ordering::Equal
        });
        Some(indexed.into_iter().map(|(_, node)| node).collect())
    }
}

// XSLTC StringComparable compares at secondary strength first. Only ties
// need canonical decomposition and the original UTF-16 character ranges.
struct CaseColumn {
    table: &'static Table,
    profile: Profile,
    upper_first: bool,
    turkic: bool,
    keys: Vec<CaseKey>,
}

struct CaseKey {
    text: Vec<u16>,
    key: Vec<u16>,
    elements: OnceCell<Vec<(u32, usize)>>,
}

impl CaseKey {
    fn spans(&self, table: &Table, mask: u32) -> impl Iterator<Item = (u32, &[u16])> {
        self.elements
            .get_or_init(|| collation::ordered_offsets(table, &self.text, 1))
            .iter()
            .scan(0, move |start, &(order, end)| {
                let span = &self.text[*start..end];
                *start = end;
                Some((order & mask, span))
            })
            .filter(|(weight, _)| *weight != 0)
    }
}

impl CaseColumn {
    fn compare(&self, a: usize, b: usize) -> Ordering {
        let (a, b) = (&self.keys[a], &self.keys[b]);
        let order = a.key.cmp(&b.key);
        if !order.is_eq() || a.text == b.text {
            return order;
        }
        let mask = match self.profile.strength {
            0 => 0xffff0000,
            1 => 0xffffff00,
            _ => u32::MAX,
        };
        for ((wa, left), (wb, right)) in a.spans(self.table, mask).zip(b.spans(self.table, mask)) {
            // Decomposition and expansions can produce zero-length spans.
            if wa == wb || left.is_empty() || right.is_empty() {
                continue;
            }
            let equal = |x: &[u16], y: &[u16]| collation::compare(self.table, x, y, 2, 1) == 0;
            let x = self.change_case(left, true);
            let y = self.change_case(right, true);
            if !equal(&x, &y) {
                continue;
            }
            let upper = |text: &[u16], up: &[u16]| {
                if equal(text, up) {
                    Some(true)
                } else if equal(text, &self.change_case(text, false)) {
                    Some(false)
                } else {
                    None
                }
            };
            if let (Some(l), Some(r)) = (upper(left, &x), upper(right, &y))
                && l != r
            {
                return if l == self.upper_first {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
        }
        collation::compare(
            self.table,
            &a.text,
            &b.text,
            self.profile.strength,
            self.profile.decomposition,
        )
        .cmp(&0)
    }

    fn change_case(&self, text: &[u16], upper: bool) -> Vec<u16> {
        let mut value = String::from_utf16_lossy(text);
        if self.turkic {
            value = if upper {
                value.replace('i', "İ")
            } else {
                value.replace('I', "ı").replace('İ', "i")
            };
        }
        let mapped = if upper {
            value.to_uppercase()
        } else {
            value.to_lowercase()
        };
        mapped.encode_utf16().collect()
    }
}
