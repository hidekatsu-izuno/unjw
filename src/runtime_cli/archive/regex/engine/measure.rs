//! Test-only counters. Count growth requests on the actual working vectors,
//! independent of allocator rounding or unrelated runtime allocations.
use super::*;
use std::cell::Cell;

#[derive(Default, Clone, Copy, Debug)]
struct Counts {
    attempts: usize,
    vm: usize,
    seen: usize,
    threads: usize,
    captures: usize,
}

thread_local! {
    static COUNTS: Cell<Counts> = Cell::new(Counts::default());
}

pub(super) fn attempt() {
    let mut n = COUNTS.get();
    n.attempts += 1;
    COUNTS.set(n);
}

pub(super) enum Buffer {
    Vm,
    Seen,
    Threads,
    Captures,
}

pub(super) fn grow<T>(kind: Buffer, v: &Vec<T>, required: usize) {
    if required > v.capacity() {
        let mut n = COUNTS.get();
        match kind {
            Buffer::Vm => n.vm += 1,
            Buffer::Seen => n.seen += 1,
            Buffer::Threads => n.threads += 1,
            Buffer::Captures => n.captures += 1,
        }
        COUNTS.set(n);
    }
}

fn program(pattern: &str) -> Program {
    Program::compile(&pattern.encode_utf16().collect::<Vec<_>>(), 0, 25)
        .unwrap_or_else(|e| panic!("{}", e.message))
}

#[test]
fn direct_input_only_borrows_for_bounded_searches() {
    for expression in ["猫", "id=42", "(id)=([0-9])"] {
        let p = program(expression);
        assert!(p.can_borrow_input(abi::MATCHES), "{expression}");
        assert!(p.can_borrow_input(abi::FIND), "{expression}");
    }
    for expression in ["[0-9]+", "id=(?<num>[0-9]+)", "猫([a-z]*)"] {
        let p = program(expression);
        assert!(p.can_borrow_input(abi::FIND), "{expression}");
        assert!(p.can_borrow_input(abi::MATCHES), "{expression}");
    }
    for expression in ["a{2,}", "id=(([0-9]{3,7}))"] {
        let p = program(expression);
        assert!(p.can_borrow_input(abi::MATCHES), "{expression}");
        assert!(p.can_borrow_input(abi::LOOKING_AT), "{expression}");
        assert!(!p.can_borrow_input(abi::FIND), "{expression}");
        assert!(!p.can_borrow_input(abi::FIND_AT), "{expression}");
    }
    for expression in ["(?i)ab", "ab|cd", "a+b", "a+b+", "(?=ab)", "(a)\\1", "💻"] {
        assert!(
            !program(expression).can_borrow_input(abi::FIND),
            "{expression}"
        );
    }
    assert!(!program(&"a".repeat(129)).can_borrow_input(abi::FIND));
}

fn run(
    p: &Program,
    text: Text<'_>,
    work: &mut Workspace,
    groups: &mut Vec<i32>,
    search: bool,
) -> (bool, bool, bool) {
    let bounds = Bounds {
        from: 0,
        to: text.len(),
        anchoring: true,
        transparent: false,
        previous: 0,
    };
    let mut ends = EndState::default();
    let result = p.find(
        text,
        bounds,
        0,
        search,
        !search,
        &mut ends,
        work,
        Some(groups),
    );
    let matched = result.is_some();
    if let Some(found) = result {
        *groups = found;
    } else {
        groups.clear();
    }
    (matched, ends.hit, ends.required)
}

#[test]
fn terminal_run_needs_no_shorter_candidates() {
    let p = program("id=(([0-9]+))");
    let mut input = format!("id={}x", "4".repeat(65537));
    for matches in [false, true] {
        let wide: Vec<_> = input.encode_utf16().collect();
        for text in [Text::Latin1(input.as_bytes()), Text::Utf16(&wide)] {
            let mut work = Workspace::default();
            let mut groups = Vec::new();
            assert_eq!(
                run(&p, text, &mut work, &mut groups, false),
                (matches, matches, false)
            );
            assert_eq!(work.outer.as_ref().unwrap().choices.capacity(), 0);
            if matches {
                assert_eq!(groups, [0, 65540, 3, 65540, 3, 65540]);
            }
        }
        input.pop();
    }
}

#[test]
fn workspace_growth() {
    for size in [128, 256, 4096] {
        let input = format!("{}ABCX", "a".repeat(size));
        let wide: Vec<_> = input.encode_utf16().collect();
        for text in [Text::Latin1(input.as_bytes()), Text::Utf16(&wide)] {
            for pattern in ["(?<=([A-Z]{2,4}))X", "(a|aa)+ABCX", "(a+)+ABCX", "a+ABCX"] {
                let p = program(pattern);
                let mut work = Workspace::default();
                let mut groups = Vec::new();
                for pass in 0..3 {
                    COUNTS.set(Counts::default());
                    assert!(run(&p, text, &mut work, &mut groups, true).0);
                    let n = COUNTS.get();
                    if pass != 1 {
                        println!("{pattern} length={} pass={pass} {n:?}", text.len());
                    }
                    if p.ordered.is_some() {
                        assert_eq!(n.attempts, 0);
                        if p.groups == 0 {
                            assert_eq!(n.captures, 0);
                        }
                        if pass == 0 {
                            assert!(n.threads > 0 && n.seen > 0);
                        }
                    } else {
                        assert!(n.attempts > 0 && n.attempts <= 3 * text.len());
                        if pass == 0 {
                            assert!(n.vm > 0);
                        }
                    }
                    if pass == 2 {
                        assert_eq!(n.vm + n.seen + n.threads + n.captures, 0);
                    }
                }
            }
        }
    }
}

#[test]
fn captures_match_backtracking() {
    // Alternate programs and capture widths while retaining the same buffers.
    let mut work = Workspace::default();
    let mut groups = Vec::new();
    let mut reference_work = Workspace::default();
    let mut expected = Vec::new();
    for pattern in [
        "(a|aa)+b",
        "((a)|(b))+",
        "(a+?)(a*)",
        "(?:a|b)*",
        "(a)?(b)?",
        "a|(a+)",
        "((?:aa|b)+?)(a|b)*",
        "(a|ab)(b|)",
        "(a$|a)",
        "((a)?b){1,3}",
        "((a)b)(a|b)",
        "(a)()(b)(a?|ab)",
    ] {
        let p = program(pattern);
        assert!(p.ordered.is_some(), "{pattern}");
        let mut reference = program(pattern);
        let source: Vec<_> = pattern.encode_utf16().collect();
        let parsed = parse::parse(&source, 0, 25).unwrap_or_else(|e| panic!("{}", e.message));
        reference.ordered = None;
        reference.code = Code::compile(parsed.node);
        reference.prefix = None;
        for n in 1..256usize {
            let input: Vec<_> = (0..n.ilog2())
                .map(|i| if n & (1 << i) == 0 { b'a' } else { b'b' })
                .collect();
            for search in [true, false] {
                let text = Text::Latin1(&input);
                let actual = run(&p, text, &mut work, &mut groups, search);
                let oracle = run(&reference, text, &mut reference_work, &mut expected, search);
                assert_eq!(
                    (actual, &groups),
                    (oracle, &expected),
                    "{pattern} {input:?} search={search}"
                );
            }
        }
    }
}

#[test]
fn lookbehind_attempts() {
    for size in [128, 256] {
        let input = format!("{}ABCX", "a".repeat(size));
        let text = Text::Latin1(input.as_bytes());
        let mut p = program("(?<=([A-Z]{2,4}))X");
        let mut groups = Vec::new();
        let mut work = Workspace::default();
        COUNTS.set(Counts::default());
        let actual = run(&p, text, &mut work, &mut groups, true);
        let bounded = COUNTS.get();
        let saved = groups.clone();
        // Change only the range of candidates, keeping scratch reuse enabled.
        let Op::Assert(_, _, span) = &mut p.code.ops[0] else {
            panic!()
        };
        assert!(span.take().is_some());
        COUNTS.set(Counts::default());
        let expected = run(&p, text, &mut Workspace::default(), &mut groups, true);
        let full = COUNTS.get();
        assert_eq!((actual, saved), (expected, groups));
        // The lookbehind succeeds at both C and X on its first candidate.
        assert_eq!(bounded.attempts, size * 3 - 1);
        assert_eq!(full.attempts, (size + 2) * (size + 3) / 2 + 6);
        println!("length={} bounded={bounded:?} full={full:?}", input.len());
    }
}
