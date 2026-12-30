//! Split independent XML members and validator definitions before linking.
//! The host already selects each member separately. Keep a method and all
//! its parameters together so only declared overloads can become candidates.
use quick_xml::{Reader, events::Event};
use std::ops::Range;

// Read byte offsets only. The normal deployment parser validates namespaces,
// ordering, duplicate declarations and constraints on each completed candidate.
fn groups(xml: &str) -> Option<Vec<Range<usize>>> {
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    let mut start = None;
    let mut ranges = Vec::new();
    loop {
        let before = reader.buffer_position() as usize;
        let event = reader.read_event().ok()?;
        let end = reader.buffer_position() as usize;
        match event {
            Event::Start(ref tag) | Event::Empty(ref tag) => {
                if matches!(
                    (depth, tag.local_name().as_ref()),
                    (1, "constraint-definition")
                        | (2, "field" | "getter" | "method" | "constructor")
                ) {
                    start = Some((depth, before));
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                    continue;
                }
            }
            Event::End(_) => depth = depth.checked_sub(1)?,
            Event::Eof if depth == 0 => break,
            Event::Eof | Event::DocType(_) => return None,
            _ => continue,
        }
        if start.is_some_and(|(level, _)| level == depth)
            && let Some((_, begin)) = start.take()
            && xml.get(begin..end)?.contains('\u{1}')
        {
            ranges.push(begin..end);
        }
    }
    Some(ranges)
}

// Split before resolving annotation names. A scan can resolve one class
// slot plus its scalar arguments. With only scalar slots, keep the existing
// single candidate and avoid extra catalogue entries.
pub(super) fn recipes(xml: &str, mut emit: impl FnMut(&str)) {
    use super::{Name, attribute};
    // Each definition has its own runtime selection slot. Keep its policy
    // and validator names together, independent of other definitions.
    if xml.contains("validated-by")
        && xml.match_indices('\u{1}').any(|(i, _)| {
            let (prefix, tail) = (&xml[..i], &xml[i + 1..]);
            matches!(attribute(prefix, tail), Some(Name::IncludeValidators))
                || matches!(super::class_value(prefix, tail), Some(Name::Validator))
        })
    {
        return each(xml, emit);
    }
    let mut constraint = false;
    let mut declarations = 0;
    for (i, _) in xml.match_indices('\u{1}') {
        match attribute(&xml[..i], &xml[i + 1..]) {
            Some(Name::Constraint | Name::ShortConstraint) => constraint = true,
            Some(Name::Member | Name::Parameter) => {}
            _ => continue,
        }
        declarations += 1;
        if constraint && declarations > 1 {
            return each(xml, emit);
        }
    }
    emit(xml);
}

pub(super) fn each(xml: &str, mut emit: impl FnMut(&str)) {
    if !xml
        .split_once('\u{1}')
        .is_some_and(|(_, tail)| tail.contains('\u{1}'))
    {
        emit(xml);
        return;
    }
    let Some(ranges) = groups(xml) else { return };
    if ranges.len() < 2 {
        emit(xml);
        return;
    }
    // Retain all static declarations, package names and bean settings.
    // Never multiply the candidate sets of unrelated declarations.
    let mut fixed = String::with_capacity(xml.len());
    let mut cursor = 0;
    for range in &ranges {
        fixed.push_str(&xml[cursor..range.start]);
        cursor = range.end;
    }
    fixed.push_str(&xml[cursor..]);
    if fixed.contains('\u{1}') {
        return;
    }
    let mut removed = 0;
    for range in ranges {
        let at = range.start - removed;
        let member = &xml[range];
        fixed.insert_str(at, member);
        emit(&fixed);
        fixed.replace_range(at..at + member.len(), "");
        removed += member.len();
    }
}

#[cfg(test)]
mod tests {
    use super::each;

    #[test]
    fn split_only_independent_members() {
        let prefix =
            "<m:constraint-mappings xmlns:m='urn:test'><m:bean class='例'><m:field name='fixed'/>";
        let first = "<m:field name='\x01'><message><![CDATA[</m:field>]]></message></m:field>";
        let gap = "<!-- <m:getter/> -->";
        let second =
            "<m:method name='\x01'><parameter type='\x01'/><parameter type='\x01'/></m:method>";
        let next = "</m:bean><m:bean class='B'>";
        let third = "<m:getter name='\x01'/>";
        let end = "</m:bean></m:constraint-mappings>";
        let mut result = Vec::new();
        each(
            &format!("{prefix}{first}{gap}{second}{next}{third}{end}"),
            |s| result.push(s.to_owned()),
        );
        assert_eq!(
            result,
            [
                format!("{prefix}{first}{gap}{next}{end}"),
                format!("{prefix}{gap}{second}{next}{end}"),
                format!("{prefix}{gap}{next}{third}{end}"),
            ]
        );
    }

    #[test]
    fn separate_constraint_names_but_share_scalar_slots() {
        let xml = "<m><bean><field name='a'><constraint annotation='\x01'/></field><getter name='b'><constraint annotation='jakarta.validation.constraints.\x01'/></getter></bean></m>";
        let mut parts = Vec::new();
        super::recipes(xml, |s| parts.push(s.to_owned()));
        assert_eq!(parts.len(), 2);
        assert!(parts.iter().all(|s| s.matches('\x01').count() == 1));
        let scalar = "<m><bean><field name='a'><constraint annotation='\x01'/></field><field name='b'><constraint annotation='Size'><element name='min'>\x01</element></constraint></field></bean></m>".to_owned();
        parts.clear();
        super::recipes(&scalar, |s| parts.push(s.to_owned()));
        assert_eq!(parts, [scalar]);
    }

    #[test]
    fn split_definitions_without_separating_their_policies() {
        let first = "<m:constraint-definition annotation='A'><m:validated-by include-existing-validators='\x01'><m:value>\x01</m:value></m:validated-by></m:constraint-definition>";
        let second = "<m:constraint-definition annotation='B'><m:validated-by><m:value>\x01</m:value></m:validated-by></m:constraint-definition>";
        let mut parts = Vec::new();
        super::recipes(&format!("<m>{first}{second}</m>"), |s| {
            parts.push(s.to_owned())
        });
        assert_eq!(
            parts,
            [format!("<m>{first}</m>"), format!("<m>{second}</m>")]
        );
    }

    #[test]
    fn do_not_discard_unbound_owners() {
        each(
            "<m><bean class='\x01'><field name='\x01'/><getter name='\x01'/></bean></m>",
            |_| panic!(),
        );
    }
}
