//! Number siblings in source order even when xsl:sort changes processing order.
use super::*;
use unjw::java::identifier::{CharacterProperty, character_property, digit_value};
use std::collections::HashSet;

// Simple unions can be tested while counting. Only paths and predicates
// require a snapshot-local XPath result. Scope those by instruction and
// attribute, since the same prefix can have different local bindings.
#[derive(Clone, PartialEq, Eq, Hash)]
enum PatternKey {
    Names(Arc<[String]>),
    Path(Id, bool),
}
struct Pattern {
    key: PatternKey,
    filters: Vec<pattern::Filter>,
    attributes: bool,
}
type Results = HashMap<PatternKey, HashSet<usize>>;
impl Pattern {
    fn parse(tree: &Tree, id: Id, source: &str, from: bool) -> Option<Self> {
        let branches = pattern::branches(source)?;
        if let Some(names) = branches
            .iter()
            .map(|key| pattern::step(tree, id, key).map(|(name, _)| name))
            .collect::<Option<Vec<_>>>()
        {
            return Some(Self {
                attributes: names.iter().any(|name| name.starts_with('@')),
                key: PatternKey::Names(names.into()),
                filters: vec![],
            });
        }
        let mut filters = vec![];
        let mut attributes = false;
        for (i, branch) in branches.into_iter().enumerate() {
            let (kind, filter) = pattern::Filter::compile(tree, id, branch, i)?;
            attributes |= kind.starts_with('@');
            filters.push(filter);
        }
        Some(Self {
            key: PatternKey::Path(id, from),
            filters,
            attributes,
        })
    }

    fn prepare(&self, doc: &fastxml::XmlDocument, results: &mut Results) -> Option<()> {
        if self.filters.is_empty() || results.contains_key(&self.key) {
            return Some(());
        }
        let mut ids = HashSet::new();
        for filter in &self.filters {
            ids.extend(filter.nodes(doc)?.iter().map(XmlNode::id));
        }
        results.insert(self.key.clone(), ids);
        Some(())
    }

    fn matches(&self, node: &XmlNode, results: &Results) -> bool {
        match &self.key {
            PatternKey::Names(keys) => {
                let mut found = false;
                pattern::candidates(node, |s| found |= keys.iter().any(|name| name == s));
                found
            }
            PatternKey::Path(..) => results[&self.key].contains(&node.id()),
        }
    }
}

pub(super) struct Number {
    value: Option<Select>,
    count: Option<Pattern>,
    from: Option<Pattern>,
    level: Level,
    format: AttributeValue,
    lang: Option<AttributeValue>,
    letter_value: Option<AttributeValue>,
    grouping: Option<(AttributeValue, AttributeValue)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Single,
    Multiple,
    Any,
}

// Snapshot-local positions. For the default pattern index all expanded
// names in one pass, including when every sibling has a different name.
#[derive(Default)]
pub(super) struct Index {
    defaults: HashMap<usize, usize>,
    results: Results,
    document: HashMap<(Option<PatternKey>, Option<PatternKey>, bool), HashMap<usize, usize>>,
    patterns: HashMap<PatternKey, HashMap<usize, usize>>,
}

fn default_key(node: &XmlNode) -> Option<String> {
    let mut key = None;
    // The last candidate is the most specific (expanded name or PI target).
    pattern::candidates(node, |s| key = Some(s.to_owned()));
    key
}

fn matches(node: &XmlNode, key: &str) -> bool {
    let mut found = false;
    pattern::candidates(node, |s| found |= s == key);
    found
}

impl Index {
    // Walk once per distinct count/from combination. A default count
    // tracks each expanded name separately in the same traversal.
    fn document_position(
        &mut self,
        node: &XmlNode,
        number: &Number,
        external: bool,
        doc: &fastxml::XmlDocument,
        eval: &XPathEvaluator,
    ) -> Option<usize> {
        if node.get_type() == NodeType::Namespace {
            return None;
        }
        // DTM places attributes immediately after their owner. Only
        // materialize that axis when it can affect the requested counter.
        let attributes = node.get_type() == NodeType::Attribute
            || number
                .count
                .iter()
                .chain(number.from.iter())
                .any(|p| p.attributes);
        let key = (
            number.count.as_ref().map(|p| p.key.clone()),
            number.from.as_ref().map(|p| p.key.clone()),
            attributes,
        );
        if let std::collections::hash_map::Entry::Vacant(slot) = self.document.entry(key.clone()) {
            let attrs = if attributes {
                Some(fastxml::xpath::parse_xpath("@*").ok()?)
            } else {
                None
            };
            let mut stack = vec![doc.document_node()];
            let mut positions = HashMap::new();
            let mut totals = HashMap::new();
            let mut current = 0;
            // XSLTC walks backwards to the primary document handle. In
            // secondary documents a matching from pattern must stop it first.
            let mut bounded = !external;
            while let Some(next) = stack.pop() {
                if number
                    .from
                    .as_ref()
                    .is_some_and(|key| key.matches(&next, &self.results))
                {
                    bounded = true;
                    totals.clear();
                    current = 0;
                } else if let Some(key) = &number.count {
                    current += usize::from(key.matches(&next, &self.results));
                } else if let Some(key) = default_key(&next) {
                    let total = totals.entry(key).or_insert(0);
                    *total += 1;
                    current = *total;
                }
                if bounded {
                    positions.insert(next.id(), current);
                }
                stack.extend(next.get_child_nodes().into_iter().rev());
                if let Some(expr) = &attrs
                    && next.get_type() == NodeType::Element
                {
                    let nodes = eval.evaluate_expr_from(expr, &next).ok()?.into_nodes();
                    stack.extend(nodes.into_iter().rev());
                }
            }
            slot.insert(positions);
        }
        self.document.get(&key)?.get(&node.id()).copied()
    }

    fn position(&mut self, node: &XmlNode, count: Option<&Pattern>) -> Option<usize> {
        if matches!(node.get_type(), NodeType::Document | NodeType::Attribute) {
            return Some(1);
        }
        let positions = match count {
            Some(key) => self.patterns.entry(key.key.clone()).or_default(),
            None => &mut self.defaults,
        };
        if let Some(&n) = positions.get(&node.id()) {
            return Some(n);
        }
        let mut totals = HashMap::new();
        let mut n = 0;
        for child in node.get_parent()?.get_child_nodes() {
            let pos = if let Some(key) = count {
                if !key.matches(&child, &self.results) {
                    continue;
                }
                n += 1;
                n
            } else {
                let Some(key) = default_key(&child) else {
                    continue;
                };
                let total = totals.entry(key).or_insert(0);
                *total += 1;
                *total
            };
            positions.insert(child.id(), pos);
        }
        positions.get(&node.id()).copied()
    }
}

impl Number {
    pub(super) fn compile(tree: &Tree, id: Id) -> Option<Self> {
        if children(tree, id).next().is_some() {
            return None;
        }
        let level = match attr(tree, id, "level").as_deref() {
            None | Some("single") => Level::Single,
            Some("multiple") => Level::Multiple,
            Some("any") => Level::Any,
            _ => return None,
        };
        let from = match attr(tree, id, "from") {
            Some(key) => Some(Pattern::parse(tree, id, &key, true)?),
            None => None,
        };
        let value = match attr(tree, id, "value") {
            Some(expr) => Some(Select::parse(tree, id, &expr)?),
            None => None,
        };
        let count = match attr(tree, id, "count") {
            Some(key) => Some(Pattern::parse(tree, id, &key, false)?),
            None => None,
        };
        let grouping = match (
            attr(tree, id, "grouping-size"),
            attr(tree, id, "grouping-separator"),
        ) {
            (Some(size), Some(separator)) => Some((
                AttributeValue::parse(tree, id, &size)?,
                AttributeValue::parse(tree, id, &separator)?,
            )),
            _ => None,
        };
        let format =
            AttributeValue::parse(tree, id, attr(tree, id, "format").as_deref().unwrap_or("1"))?;
        let optional = |name| match attr(tree, id, name) {
            Some(v) => Some(Some(AttributeValue::parse(tree, id, &v)?)),
            None => Some(None),
        };
        Some(Self {
            lang: optional("lang")?,
            letter_value: optional("letter-value")?,
            value,
            count,
            from,
            level,
            grouping,
            format,
        })
    }

    pub(super) fn render(&self, run: &mut Run, c: Context) -> Option<String> {
        let format = String::from_utf16(&self.format.render(run, c)?).ok()?;
        // NodeCounter evaluates lang but chooses the alphabet from the format token.
        if let Some(lang) = &self.lang {
            lang.render(run, c)?;
        }
        let alphabetic = match &self.letter_value {
            Some(v) => v
                .render(run, c)?
                .into_iter()
                .eq("alphabetic".encode_utf16()),
            None => false,
        };
        let release = run.locale.release;
        let grouping = if let Some((size, separator)) = &self.grouping {
            let size = String::from_utf16(&size.render(run, c)?)
                .ok()?
                .parse::<i32>()
                .unwrap_or(0);
            let separator = String::from_utf16(&separator.render(run, c)?).ok()?;
            (size > 0).then_some((size as usize, separator))
        } else {
            None
        };
        let format_values = |values: &[f64]| {
            format_list(
                values,
                &format,
                grouping.as_ref().map(|(size, s)| (*size, s.as_str())),
                release,
                alphabetic,
            )
        };
        // XSLTC shares a NodeCounter per level for default patterns.
        // setStartNode does not clear a previous setValue.
        let shared = self.count.is_none() && self.from.is_none();
        let slot = self.level as usize;
        let explicit = if let Some(expr) = &self.value {
            let value = (expr.evaluate(run, c)?.to_number() + 0.5).floor();
            if shared {
                run.counters[slot] = Some(value);
            }
            Some(value)
        } else if shared {
            run.counters[slot]
        } else {
            None
        };
        if let Some(value) = explicit {
            if !value.is_finite() || value == 0.0 {
                return Some(XPathResult::Number(value).to_string_value());
            }
            return format_values(&[value]);
        }
        let owner = run.documents.owner(c.node);
        let (doc, eval, numbers) = if let Some(other) = owner {
            let external = run.external.get_mut(&other.order)?;
            (&other.doc, &external.eval, &mut external.numbers)
        } else {
            (run.doc, &run.eval, &mut run.numbers)
        };
        for pattern in self.count.iter().chain(self.from.iter()) {
            pattern.prepare(doc, &mut numbers.results)?;
        }
        if self.level == Level::Any {
            if owner.is_some()
                && matches!(self.from.as_ref().map(|p| &p.key),
                Some(PatternKey::Names(names)) if names.len() == 1 && names[0] == "/")
            {
                run.documents.error.set(tr::NUMBER_VERIFY);
                return None;
            }
            let position = numbers.document_position(c.node, self, owner.is_some(), doc, eval);
            if owner.is_some() && position.is_none() && c.node.get_type() != NodeType::Namespace {
                run.documents.error.set(tr::NUMBER_BOUNDS);
            }
            let n = position?;
            return format_values(&[n as f64]);
        }
        if self.level == Level::Single && self.count.is_none() && self.from.is_none() {
            return format_values(&[numbers.position(c.node, None)? as f64]);
        }
        let mut values = Vec::new();
        let default = self.count.is_none().then(|| default_key(c.node)).flatten();

        for node in std::iter::successors(Some(c.node.clone()), |node| node.get_parent()) {
            if self
                .from
                .as_ref()
                .is_some_and(|from| from.matches(&node, &numbers.results))
            {
                break;
            }
            let selected = match &self.count {
                Some(pattern) => pattern.matches(&node, &numbers.results),
                None => matches(&node, default.as_deref()?),
            };
            if selected {
                values.push(numbers.position(&node, self.count.as_ref())? as f64);
                if self.level == Level::Single {
                    break;
                }
            }
        }
        values.reverse();
        format_values(&values)
    }
}

// Reuse the final formatting token and separator for deeper levels.
fn format_list(
    values: &[f64],
    format: &str,
    grouping: Option<(usize, &str)>,
    release: i32,
    alphabetic: bool,
) -> Option<String> {
    if values.is_empty() {
        return Some(String::new());
    }
    let alnum = |c: char| {
        c as u32 <= 0xffff
            && character_property(
                c as i32,
                release,
                CharacterProperty::IsLetterOrDigit as i32,
                0,
            ) != 0
    };
    let punctuation = |c: char| !alnum(c);
    let mut rest = format.trim_start_matches(punctuation);
    let mut result = format[..format.len() - rest.len()].to_owned();
    let mut token = "1";
    let mut separator = ".";
    for (i, &value) in values.iter().enumerate() {
        if rest.starts_with(alnum) {
            let end = rest.find(punctuation).unwrap_or(rest.len());
            token = &rest[..end];
            rest = &rest[end..];
        }
        let first = token.chars().next()?;
        let n = value as i32;
        if let Some(digit) = digit_value(first as i32, release, 10) {
            let zero = first as u32 - digit;
            // An attribute value template can exceed Rust's u16 format width.
            // Emit padding directly so the temporary holds only the actual digits.
            let digits = n.max(0).to_string();
            let width = token.chars().count().max(digits.len());
            let padding = width - digits.len();
            let zero_char = char::from_u32(zero)?;
            if let Some((size, sep)) = grouping {
                let separators = (width - 1).checked_div(size)?;
                let bytes = width
                    .checked_mul(zero_char.len_utf8())?
                    .checked_add(separators.checked_mul(sep.len())?)?;
                result.try_reserve(bytes).ok()?;
                for (index, digit) in std::iter::repeat_n(b'0', padding)
                    .chain(digits.bytes())
                    .enumerate()
                {
                    if index > 0 && (width - index) % size == 0 {
                        result.push_str(sep);
                    }
                    result.push(char::from_u32(zero + u32::from(digit - b'0'))?);
                }
            } else {
                result
                    .try_reserve(width.checked_mul(zero_char.len_utf8())?)
                    .ok()?;
                result.extend(std::iter::repeat_n(zero_char, padding));
                if zero_char == '0' {
                    result.push_str(&digits);
                } else {
                    for digit in digits.bytes() {
                        result.push(char::from_u32(zero + u32::from(digit - b'0'))?);
                    }
                }
            }
        } else if n <= 0 {
            result.push_str(&n.to_string());
        } else if matches!(first, 'I' | 'i') && !alphabetic {
            result.push_str(&roman(n as u32, first == 'i'));
        } else {
            let start = first as u32;
            let mut end = start;
            if ('α'..='ω').contains(&first) {
                end = 'ω' as u32;
            } else {
                while char::from_u32(end + 1).is_some_and(alnum) {
                    end += 1;
                }
            }
            let radix = end - start + 1;
            let mut n = n as u32;
            if radix == 1 {
                // A singleton alphabet produces one symbol per unit.
                if n > 1_000_000 {
                    return None;
                }
                result.extend(std::iter::repeat_n(first, n as usize));
            } else {
                let mut symbols = Vec::new();
                while n > 0 {
                    n -= 1;
                    symbols.push(char::from_u32(start + n % radix)?);
                    n /= radix;
                }
                result.extend(symbols.into_iter().rev());
            }
        }
        if i + 1 < values.len() {
            if let Some(start) = rest.find(alnum) {
                separator = &rest[..start];
                rest = &rest[start..];
            }
            result.push_str(separator);
        }
    }
    result.push_str(&rest[rest.trim_end_matches(punctuation).len()..]);
    Some(result)
}

fn roman(mut value: u32, lower: bool) -> String {
    if value > 4000 {
        return value.to_string();
    }
    let mut result = String::new();
    for (unit, letters) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while value >= unit {
            value -= unit;
            result.push_str(letters);
        }
    }
    if lower {
        result.make_ascii_lowercase();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_decimal_width_keeps_localized_padding_and_group_boundaries() {
        let token = "٠".repeat(65536);
        let number = format_list(&[42.], &token, None, 25, false).unwrap();
        assert_eq!(number, "٠".repeat(65534) + "٤٢");
        let grouped = format_list(&[42.], &token, Some((3, ",")), 25, false).unwrap();
        assert_eq!(grouped, "٠".to_owned() + &",٠٠٠".repeat(21844) + ",٠٤٢");
    }

    #[test]
    fn formats_levels_with_last_token_repeated() {
        assert_eq!(
            format_list(&[1234567.], "1", Some((3, ",")), 25, false).as_deref(),
            Some("1,234,567")
        );
        assert_eq!(
            format_list(&[2., 4., 27., 3.], "(I.01-a)", None, 25, false).as_deref(),
            Some("(II.04-aa-c)")
        );
        assert_eq!(
            format_list(&[1., 2., 3.], "[1]", None, 25, false).as_deref(),
            Some("[1.2.3]")
        );
        assert_eq!(
            format_list(&[], "(1)", None, 25, false).as_deref(),
            Some("")
        );
    }
}
