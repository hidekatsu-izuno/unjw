//! Inline the successful greedy path of simple anchored ASCII patterns.
//! Requiring a full match means the first successful path never needs to
//! backtrack. A failed attempt is inconclusive and goes to the full engine.
use super::*;
use crate::java::classfile::ClassFile;

enum Step {
    Capture(i32),
    Unit(Vec<(u8, u8)>, bool),
}

fn parse(source: &[u16]) -> Option<(i32, Vec<Step>)> {
    let text = String::from_utf16(source).ok()?;
    if !text.is_ascii() {
        return None;
    }
    let mut it = text
        .strip_prefix('^')?
        .strip_suffix('$')?
        .bytes()
        .peekable();
    let mut steps = vec![Step::Capture(0)];
    let mut groups = 0;
    let mut stack = Vec::new();
    while let Some(c) = it.next() {
        let ranges = match c {
            b'(' => {
                groups += 1;
                stack.push(groups);
                steps.push(Step::Capture(groups * 2));
                continue;
            }
            b')' => {
                steps.push(Step::Capture(stack.pop()? * 2 + 1));
                continue;
            }
            b'\\' => match it.next()? {
                b'd' => vec![(48, 57)],
                b'w' => vec![(48, 57), (65, 90), (95, 95), (97, 122)],
                b's' => vec![(9, 13), (32, 32)],
                _ => return None,
            },
            b'[' => {
                let mut ranges = Vec::new();
                while it.peek() != Some(&b']') {
                    let a = it.next()?;
                    if !a.is_ascii_alphanumeric() && !b"_/ .:-".contains(&a) {
                        return None;
                    }
                    let b = if it.peek() == Some(&b'-') && it.clone().nth(1) != Some(b']') {
                        it.next();
                        let b = it.next()?;
                        if !a.is_ascii_alphanumeric() || !b.is_ascii_alphanumeric() || a > b {
                            return None;
                        }
                        b
                    } else {
                        a
                    };
                    ranges.push((a, b));
                    if ranges.len() > 8 {
                        return None;
                    }
                }
                it.next();
                if ranges.is_empty() {
                    return None;
                }
                ranges
            }
            c if c.is_ascii_alphanumeric() || b" /:=,_-".contains(&c) => vec![(c, c)],
            _ => return None,
        };
        let mut count = 1;
        let plus = it.peek() == Some(&b'+');
        if plus {
            it.next();
        } else if it.peek() == Some(&b'{') {
            it.next();
            count = it.next()?.checked_sub(b'0')?;
            if !(1..=9).contains(&count) || it.next() != Some(b'}') {
                return None;
            }
        }
        for _ in 0..count {
            steps.push(Step::Unit(ranges.clone(), plus));
        }
        if steps.len() > 96 {
            return None;
        }
    }
    steps.push(Step::Capture(1));
    (stack.is_empty() && groups <= 16 && steps.len() <= 96).then_some(((groups + 1) * 2, steps))
}

pub(in crate::wasm::bytecode) fn collect<R: Read + Seek>(class: &ClassFile, link: &mut Linker<R>) {
    if crate::wasm::split::enabled() {
        return;
    }
    for i in 1..class.pool_size() {
        if link.match_literals.len() >= 4 {
            break;
        }
        if let Some([8, index, _]) = class.pool_record(i)
            && let Some(units) = class.pool_utf8(index as usize)
            && units.len() <= 160
            && units.first() == Some(&94)
            && parse(&units).is_some()
        {
            let (_, id) = link.string_literal(&units);
            link.match_literals.insert(units, id);
        }
    }
}

// Use the otherwise idle sequence conversion locals of Matcher.matches().
// Both the pristine String guard and the offsets array allocation precede us.
pub(super) fn emit<R: Read + Seek>(
    matcher: u32,
    pattern: u32,
    string: u32,
    chars: u32,
    ints: u32,
    link: &Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (input, pos, ch, len, groups, slots, text, offsets) = (1, 2, 3, 5, 6, 7, 8, 9);
    for (source, literal) in &link.match_literals {
        let Some((size, steps)) = parse(source) else {
            continue;
        };
        if std::env::var_os("UNJW_TRACE_OPTIMIZATIONS").is_some() {
            eprintln!("unjw optimize regex-anchored");
        }
        code.extend([
            W::Block(BlockType::Empty),
            W::LocalGet(slots),
            W::I32Const(size),
            W::I32Ne,
            W::BrIf(0),
        ]);
        for field_index in [FLAGS, SOURCE] {
            read(matcher, 0, PATTERN, code);
            code.extend([
                cast(pattern),
                W::StructGet {
                    struct_type_index: pattern,
                    field_index,
                },
            ]);
            if field_index == SOURCE {
                code.extend([W::Call(*literal), W::RefEq, W::I32Eqz]);
            }
            code.push(W::BrIf(0));
        }
        // Inline steps use i16 loads. A narrow array goes directly to
        // RegexFastMatch instead of widening it or duplicating the loop.
        code.extend(standard::string_storage(input, string));
        code.extend([
            W::RefTestNonNull(HeapType::Concrete(chars)),
            W::I32Eqz,
            W::BrIf(0),
        ]);
        code.extend(standard::text(input, string, chars));
        code.extend([
            W::LocalTee(text),
            W::ArrayLen,
            W::LocalSet(len),
            W::LocalGet(groups),
            cast(ints),
            W::LocalSet(offsets),
            W::I32Const(0),
            W::LocalSet(pos),
        ]);
        for step in steps {
            match step {
                Step::Capture(offset) => code.extend([
                    W::LocalGet(offsets),
                    W::I32Const(offset),
                    W::LocalGet(pos),
                    W::ArraySet(ints),
                ]),
                Step::Unit(ranges, plus) => {
                    if plus {
                        code.extend([
                            W::LocalGet(pos),
                            W::LocalSet(slots),
                            W::Block(BlockType::Empty),
                            W::Loop(BlockType::Empty),
                        ]);
                    }
                    code.extend([
                        W::LocalGet(pos),
                        W::LocalGet(len),
                        W::I32GeU,
                        W::BrIf(if plus { 1 } else { 0 }),
                        W::LocalGet(text),
                        W::LocalGet(pos),
                        W::ArrayGetU(chars),
                        W::LocalSet(ch),
                    ]);
                    for (i, (a, b)) in ranges.iter().enumerate() {
                        code.extend([W::LocalGet(ch), W::I32Const(*a as i32)]);
                        if a == b {
                            code.push(W::I32Eq)
                        } else {
                            code.extend([W::I32Sub, W::I32Const((b - a) as i32), W::I32LeU]);
                        }
                        if i > 0 {
                            code.push(W::I32Or)
                        }
                    }
                    code.extend([
                        W::I32Eqz,
                        W::BrIf(if plus { 1 } else { 0 }),
                        W::LocalGet(pos),
                        W::I32Const(1),
                        W::I32Add,
                        W::LocalSet(pos),
                    ]);
                    if plus {
                        code.extend([
                            W::Br(0),
                            W::End,
                            W::End,
                            W::LocalGet(pos),
                            W::LocalGet(slots),
                            W::I32Eq,
                            W::BrIf(0),
                        ]);
                    }
                }
            }
        }
        code.extend([W::LocalGet(pos), W::LocalGet(len), W::I32Ne, W::BrIf(0)]);
        put(
            matcher,
            0,
            FAST_MODE,
            W::I32Const(((abi::MATCHES + 1) << 1) | 1),
            code,
        );
        code.extend([
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(groups),
            cast(ints),
            W::ArrayLen,
            W::LocalSet(slots),
        ]);
    }
}
