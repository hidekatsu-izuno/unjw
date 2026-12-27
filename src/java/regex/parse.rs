//! Parses Java regular expressions and retains their UTF-16 diagnostic positions.

use std::collections::HashMap;

use crate::wasm::archive_runtime::regex as abi;

use super::{
    classes::{self, Set},
    point_at,
};

pub struct Error {
    pub message: String,
    pub index: i32,
}

type Result<T> = std::result::Result<T, Error>;

pub struct Parsed {
    pub node: Node,
    pub flags: i32,
    pub groups: usize,
    pub names: HashMap<String, usize>,
}

pub enum Node {
    Atom(Atom),
    Sequence(Vec<Node>),
    Choice(Vec<Node>),
    Group(usize, Box<Node>),
    Repeat {
        node: Box<Node>,
        min: usize,
        max: usize,
        greedy: bool,
        grouped: bool,
    },
    Assert(Assertion, Box<Node>),
}

// Pattern.Start uses the minimum length discovered before encountering
// a backtracking group loop. This affects observable end-of-input flags.
#[derive(Default)]
struct SearchLength {
    units: usize,
    variable: bool,
    stopped: bool,
}

impl Node {
    pub fn minimum_length(&self) -> usize {
        self.search_length().units
    }

    fn search_length(&self) -> SearchLength {
        let mut length = SearchLength::default();
        match self {
            Self::Atom(Atom::Anchor(..) | Atom::Reference(..)) => {}
            Self::Atom(atom) => {
                length.units = 1;
                length.variable = matches!(atom, Atom::Grapheme | Atom::Composed(_));
            }
            Self::Sequence(nodes) => {
                for item in nodes.iter().map(Self::search_length) {
                    length.units = length.units.saturating_add(item.units);
                    length.variable |= item.variable;
                    if item.stopped {
                        length.stopped = true;
                        break;
                    }
                }
            }
            Self::Choice(nodes) => {
                length.units = nodes.iter().map(Self::minimum_length).min().unwrap_or(0);
                length.variable = true;
            }
            Self::Group(_, node) | Self::Assert(Assertion::Atomic, node) => {
                return node.search_length();
            }
            Self::Repeat {
                node,
                min,
                max,
                grouped,
                ..
            } => {
                let body = node.search_length();
                length.variable = body.variable || min != max;
                if *grouped && body.variable && !(*min == 0 && *max == 1) {
                    length.stopped = true;
                } else {
                    length.units = body.units.saturating_mul(*min);
                }
            }
            Self::Assert(..) => {}
        }
        length
    }
}

pub enum Atom {
    Rune(Set),
    Canonical(super::canonical::Literal),
    Composed(Set),
    Dot(i32),
    LineBreak,
    Grapheme,
    Anchor(Anchor, i32),
    Reference(usize, i32),
}

#[derive(Clone, Copy)]
pub enum Anchor {
    LineStart,
    LineEnd,
    Start,
    LastEnd,
    FinalEnd,
    End,
    Word(bool),
    Grapheme,
}

#[derive(Clone, Copy)]
pub enum Assertion {
    Ahead(bool),
    Behind { positive: bool, points: bool },
    Atomic,
}

#[derive(Clone, Copy)]
struct Token {
    point: u32,
    at: usize,
    literal: bool,
}

pub fn parse(source: &[u16], flags: i32, release: i32) -> Result<Parsed> {
    let flags = if flags & abi::UNICODE_CHARACTER_CLASS != 0 {
        flags | abi::UNICODE_CASE
    } else {
        flags
    };
    if flags & abi::LITERAL != 0 {
        let mut cursor = 0;
        let mut points = Vec::new();
        while cursor < source.len() {
            let (point, width) = point_at(source, cursor);
            points.push(Node::Atom(Atom::Rune(Set::literal(point, flags))));
            cursor += width;
        }
        return Ok(Parsed {
            node: Node::Sequence(points),
            flags,
            groups: 0,
            names: HashMap::new(),
        });
    }
    if flags & abi::CANON_EQ == 0 {
        return parse_tokens(source, flags, release, false);
    }
    // An ASCII pattern can still match non-ASCII input (K and the Kelvin sign).
    if source.iter().all(|&unit| unit < 128) {
        return parse_tokens(source, flags, release, true);
    }
    // Expanding inside a quoted span would turn the generated regex
    // syntax into literal text. Match those clusters directly instead.
    let quoted = source.windows(2).any(|w| w == [92, 81])
        && tokenize(source).iter().any(|token| token.literal);
    let expand = !quoted && (release == 8 || source.windows(2).any(|w| w[0] == 92 && w[1] >= 128));
    let rewritten = super::canonical::rewrite(source, release, expand);
    let result = parse_tokens(
        rewritten.as_deref().unwrap_or(source),
        flags,
        release,
        release == 8 || !expand || rewritten.is_none(),
    );
    if !expand
        && !quoted
        && result.is_err()
        && let Some(diagnostic) = super::canonical::rewrite(source, release, true)
    {
        return parse_tokens(&diagnostic, flags, release, false);
    }
    result
}

fn parse_tokens(source: &[u16], flags: i32, release: i32, canonical: bool) -> Result<Parsed> {
    let tokens = tokenize(source);
    let mut parser = Parser {
        canonical: canonical.then_some(source),
        // OpenJDK chooses BehindS if the remaining source contains a
        // supplementary point or an unpaired surrogate, including the suffix.
        escaped_supplementary: 0,
        last_supplementary: tokens
            .iter()
            .rposition(|t| t.point > 0xffff || (0xd800..=0xdfff).contains(&t.point)),
        tokens,
        cursor: 0,
        length: source.len(),
        flags,
        groups: 0,
        names: HashMap::new(),
        release,
        depth: 0,
    };
    let node = parser.choice()?;
    if parser.peek().is_some() {
        let mut error = parser.error("Unmatched closing ')'");
        error.index -= 1;
        return Err(error);
    }
    Ok(Parsed {
        node,
        flags: parser.flags,
        groups: parser.groups,
        names: parser.names,
    })
}

fn tokenize(source: &[u16]) -> Vec<Token> {
    let mut cursor = 0;
    let mut literal = false;
    let mut tokens = Vec::new();
    while cursor < source.len() {
        let at = cursor;
        let (point, width) = point_at(source, cursor);
        cursor += width;
        if point == 92
            && let Some(&next) = source.get(cursor)
        {
            if (!literal && next == 81) || (literal && next == 69) {
                literal = !literal;
                cursor += 1;
                continue;
            }
            if !literal {
                tokens.push(Token {
                    point,
                    at,
                    literal: false,
                });
                let (point, width) = point_at(source, cursor);
                tokens.push(Token {
                    point,
                    at: cursor,
                    literal: false,
                });
                cursor += width;
                continue;
            }
        }
        tokens.push(Token { point, at, literal });
    }
    tokens
}

struct Parser<'a> {
    canonical: Option<&'a [u16]>,
    tokens: Vec<Token>,
    last_supplementary: Option<usize>,
    escaped_supplementary: usize,
    cursor: usize,
    length: usize,
    flags: i32,
    groups: usize,
    names: HashMap<String, usize>,
    release: i32,
    depth: usize,
}

impl Parser<'_> {
    fn error(&self, message: &'static str) -> Error {
        Error {
            message: message.into(),
            index: self
                .tokens
                .get(self.cursor)
                .map_or(self.length, |token| token.at) as i32,
        }
    }

    fn previous_error(&self, message: impl Into<String>) -> Error {
        Error {
            message: message.into(),
            index: self
                .tokens
                .get(self.cursor.saturating_sub(1))
                .map_or(self.length, |token| token.at) as i32,
        }
    }

    fn peek(&mut self) -> Option<Token> {
        loop {
            let token = *self.tokens.get(self.cursor)?;
            if token.literal || self.flags & abi::COMMENTS == 0 {
                return Some(token);
            }
            match token.point {
                9..=13 | 32 => self.cursor += 1,
                35 => {
                    self.cursor += 1;
                    while self
                        .tokens
                        .get(self.cursor)
                        .is_some_and(|token| !line_terminator(token.point, self.flags))
                    {
                        self.cursor += 1;
                    }
                    // The comment consumes its terminator, including NEL, LS and PS.
                    if self.cursor < self.tokens.len() {
                        self.cursor += 1;
                    }
                }
                _ => return Some(token),
            }
        }
    }

    fn take(&mut self, point: u8) -> bool {
        if self
            .peek()
            .is_some_and(|token| !token.literal && token.point == u32::from(point))
        {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.peek()?;
        self.cursor += 1;
        Some(token)
    }

    fn raw(&mut self) -> Option<Token> {
        let token = *self.tokens.get(self.cursor)?;
        self.cursor += 1;
        Some(token)
    }

    fn choice(&mut self) -> Result<Node> {
        let first = self.sequence()?;
        if !self.take(b'|') {
            return Ok(first);
        }
        let mut branches = vec![first];
        loop {
            branches.push(self.sequence()?);
            if !self.take(b'|') {
                return Ok(Node::Choice(branches));
            }
        }
    }

    fn sequence(&mut self) -> Result<Node> {
        let mut nodes = Vec::new();
        while self
            .peek()
            .is_some_and(|token| token.literal || !matches!(token.point, 41 | 124))
        {
            let grouped = self.peek().is_some_and(|t| !t.literal && t.point == 40);
            let atom = self.atom()?;
            nodes.push(self.quantified(atom, grouped)?);
        }
        Ok(if nodes.len() == 1 {
            nodes.pop().unwrap()
        } else {
            Node::Sequence(nodes)
        })
    }

    // OpenJDK normalizes literal text before interpreting embedded
    // flags. Embedded (?c) still affects classes and property escapes.
    fn cluster(&self, token: Token) -> Option<&[u16]> {
        let source = self.canonical?;
        let end = crate::java::grapheme::Grapheme::new(self.release).next(source, token.at);
        Some(&source[token.at..end])
    }

    fn literal(&mut self, token: Token) -> Atom {
        if let Some(cluster) = self.cluster(token)
            && let Some(literal) = super::canonical::Literal::compile(cluster, self.flags)
        {
            let end = token.at + cluster.len();
            while self.tokens.get(self.cursor).is_some_and(|t| t.at < end) {
                self.cursor += 1;
            }
            return Atom::Canonical(literal);
        }
        Atom::Rune(Set::literal(token.point, self.flags))
    }

    fn predicate(&self, set: Set) -> Atom {
        if self.release >= 11 && self.flags & abi::CANON_EQ != 0 {
            Atom::Composed(set)
        } else {
            Atom::Rune(set)
        }
    }

    fn atom(&mut self) -> Result<Node> {
        let token = self.next().expect("checked regex token");
        if token.literal {
            return Ok(Node::Atom(self.literal(token)));
        }
        let atom = match token.point {
            40 => return self.group(),
            91 => {
                let set = self.class()?;
                self.predicate(set)
            }
            92 => self.escape(false)?,
            46 => Atom::Dot(self.flags),
            94 => Atom::Anchor(Anchor::LineStart, self.flags),
            36 => Atom::Anchor(Anchor::LineEnd, self.flags),
            42 | 43 | 63 => return Err(self.previous_error("Dangling meta character")),
            123 => return Err(self.error("Illegal repetition")),
            _ => self.literal(token),
        };
        Ok(Node::Atom(atom))
    }

    fn quantified(&mut self, node: Node, grouped: bool) -> Result<Node> {
        let (min, max) = if self.take(b'*') {
            (0, usize::MAX)
        } else if self.take(b'+') {
            (1, usize::MAX)
        } else if self.take(b'?') {
            (0, 1)
        } else if self.take(b'{') {
            let min = self.decimal()?.ok_or_else(|| {
                if self.release <= 11 {
                    // The Java 8 and 11 parsers peek past the opening brace.
                    let mut error = self.previous_error("Illegal repetition");
                    error.index -= 1;
                    error
                } else {
                    self.error("Illegal repetition")
                }
            })?;
            let max = if self.take(b',') {
                self.decimal()?.unwrap_or(usize::MAX)
            } else {
                min
            };
            if !self.take(b'}') {
                return Err(self.error("Unclosed counted closure"));
            }
            if min > max {
                return Err(self.previous_error("Illegal repetition range"));
            }
            (min, max)
        } else {
            return Ok(node);
        };
        let greedy = !self.take(b'?');
        let possessive = greedy && self.take(b'+');
        let repeated = Node::Repeat {
            node: Box::new(node),
            min,
            max,
            greedy,
            grouped: grouped && !possessive,
        };
        Ok(if possessive {
            Node::Assert(Assertion::Atomic, Box::new(repeated))
        } else {
            repeated
        })
    }

    fn decimal(&mut self) -> Result<Option<usize>> {
        let mut value: Option<usize> = None;
        while let Some(token) = self
            .peek()
            .filter(|token| !token.literal && (48..=57).contains(&token.point))
        {
            self.cursor += 1;
            let next = value.unwrap_or(0) * 10 + (token.point - 48) as usize;
            if next > i32::MAX as usize {
                return Err(self.previous_error("Illegal repetition range"));
            }
            value = Some(next);
        }
        Ok(value)
    }

    fn group(&mut self) -> Result<Node> {
        let previous = self.flags;
        let mut capture = None;
        let mut assertion = None;
        if self.take(b'?') {
            if self.take(b':') {
                // Non-capturing group.
            } else if self.take(b'=') {
                assertion = Some(Assertion::Ahead(true));
            } else if self.take(b'!') {
                assertion = Some(Assertion::Ahead(false));
            } else if self.take(b'>') {
                assertion = Some(Assertion::Atomic);
            } else if self.take(b'<') {
                let positive = self.take(b'=');
                if positive || self.take(b'!') {
                    assertion = Some(Assertion::Behind {
                        positive,
                        points: self.last_supplementary.is_some_and(|i| i >= self.cursor),
                    });
                } else {
                    let name = self.group_name()?;
                    self.groups += 1;
                    if self.names.insert(name, self.groups).is_some() {
                        return Err(self.previous_error("Named capturing group is already defined"));
                    }
                    capture = Some(self.groups);
                }
            } else {
                self.flags()?;
                if self.take(b')') {
                    return Ok(Node::Sequence(Vec::new()));
                }
                if !self.take(b':') {
                    return Err(self.error("Unknown inline modifier"));
                }
            }
        } else {
            self.groups += 1;
            capture = Some(self.groups);
        }
        let start = self.cursor;
        let body = self.nested(|parser| parser.choice())?;
        // Escapes can decode to a supplementary point even in ASCII source.
        if let Some(Assertion::Behind { points, .. }) = &mut assertion {
            *points |= self.escaped_supplementary > start;
        }
        if !self.take(b')') {
            return Err(self.error("Unclosed group"));
        }
        self.flags = previous;
        Ok(match (capture, assertion) {
            (Some(group), _) => Node::Group(group, Box::new(body)),
            (_, Some(assertion)) => Node::Assert(assertion, Box::new(body)),
            _ => body,
        })
    }

    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        if self.depth == 240 {
            return Err(self.error("Stack overflow during pattern compilation"));
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn flags(&mut self) -> Result<()> {
        let mut clear = false;
        while let Some(token) = self.peek().filter(|token| !token.literal) {
            let bit = match token.point {
                100 => abi::UNIX_LINES,
                105 => abi::CASE_INSENSITIVE,
                120 => abi::COMMENTS,
                109 => abi::MULTILINE,
                115 => abi::DOTALL,
                117 => abi::UNICODE_CASE,
                85 => abi::UNICODE_CHARACTER_CLASS | abi::UNICODE_CASE,
                99 => abi::CANON_EQ,
                45 if !clear => {
                    clear = true;
                    self.cursor += 1;
                    continue;
                }
                _ => break,
            };
            self.cursor += 1;
            if clear {
                self.flags &= !bit;
            } else {
                self.flags |= bit;
            }
        }
        Ok(())
    }

    fn group_name(&mut self) -> Result<String> {
        let Some(first) = self
            .next()
            .filter(|token| matches!(token.point, 65..=90 | 97..=122))
        else {
            return Err(
                self.previous_error("capturing group name does not start with a Latin letter")
            );
        };
        let mut name = String::from(first.point as u8 as char);
        while let Some(token) = self
            .peek()
            .filter(|token| matches!(token.point, 48..=57 | 65..=90 | 97..=122))
        {
            self.cursor += 1;
            name.push(token.point as u8 as char);
        }
        if !self.take(b'>') {
            return Err(self.error("named capturing group is missing trailing '>'"));
        }
        Ok(name)
    }

    fn class(&mut self) -> Result<Set> {
        let invert = self.take(b'^');
        let mut alternatives = Vec::new();
        let mut intersections = Vec::new();
        loop {
            if !alternatives.is_empty() && self.take(b']') {
                break;
            }
            if !alternatives.is_empty() && self.take(b'&') {
                if self.take(b'&') {
                    intersections.push(Set::Union(std::mem::take(&mut alternatives)));
                    continue;
                }
                alternatives.push(Set::literal(38, self.flags));
                continue;
            }
            let (left, point) = self.class_atom()?;
            if let Some(start) = point
                && self.take(b'-')
            {
                if self
                    .peek()
                    .is_some_and(|token| !token.literal && matches!(token.point, 91 | 93))
                {
                    alternatives.extend([left, Set::literal(45, self.flags)]);
                } else {
                    let (_, end) = self.class_atom()?;
                    let Some(end) = end.filter(|&end| end >= start) else {
                        return Err(self.previous_error("Illegal character range"));
                    };
                    alternatives.push(Set::Range(start, end, self.flags));
                }
            } else {
                alternatives.push(left);
            }
        }
        let union = Set::Union(alternatives);
        let set = if intersections.is_empty() {
            union
        } else {
            intersections.push(union);
            Set::Intersect(intersections)
        };
        Ok(if invert { set.negate() } else { set })
    }

    fn class_atom(&mut self) -> Result<(Set, Option<u32>)> {
        let Some(token) = self.next() else {
            return Err(self.previous_error("Unclosed character class"));
        };
        match (token.literal, token.point) {
            (false, 91) => Ok((self.nested(|parser| parser.class())?, None)),
            (false, 92) => match self.escape(true)? {
                Atom::Rune(set @ Set::Range(first, last, _)) if first == last => {
                    Ok((set, Some(first)))
                }
                Atom::Rune(set) => Ok((set, None)),
                _ => Err(self.previous_error("Illegal/unsupported escape sequence")),
            },
            (_, point) => Ok((Set::literal(point, self.flags), Some(point))),
        }
    }

    fn escape(&mut self, in_class: bool) -> Result<Atom> {
        let Some(token) = self.raw() else {
            return Err(self.error("Unexpected internal error"));
        };
        if let Some(set) = classes::predefined(token.point, self.flags) {
            return Ok(Atom::Rune(set));
        }
        match token.point {
            112 | 80 => {
                let set = self.property(token.point == 80)?;
                return Ok(if in_class {
                    Atom::Rune(set)
                } else {
                    self.predicate(set)
                });
            }
            82 if !in_class => return Ok(Atom::LineBreak),
            88 if !in_class && self.release >= 9 => return Ok(Atom::Grapheme),
            98 if !in_class && self.release >= 9 && self.grapheme_suffix()? => {
                return Ok(Atom::Anchor(Anchor::Grapheme, self.flags));
            }
            65 | 71 | 90 | 122 | 98 | 66 if !in_class => {
                let anchor = match token.point {
                    65 => Anchor::Start,
                    71 => Anchor::LastEnd,
                    90 => Anchor::FinalEnd,
                    122 => Anchor::End,
                    98 => Anchor::Word(true),
                    _ => Anchor::Word(false),
                };
                return Ok(Atom::Anchor(anchor, self.flags));
            }
            49..=57 if !in_class => {
                let mut group = (token.point - 48) as usize;
                while let Some(next) = self.peek().filter(|token| (48..=57).contains(&token.point))
                {
                    let extended = group * 10 + (next.point - 48) as usize;
                    if extended > self.groups {
                        break;
                    }
                    self.cursor += 1;
                    group = extended;
                }
                return Ok(Atom::Reference(group, self.flags));
            }
            107 if !in_class => {
                if !self.take(b'<') {
                    return Err(
                        self.error("named capturing group reference does not start with '<'")
                    );
                }
                let name = self.group_name()?;
                let group =
                    self.names.get(&name).copied().ok_or_else(|| {
                        self.previous_error("named capturing group does not exist")
                    })?;
                return Ok(Atom::Reference(group, self.flags));
            }
            _ => {}
        }
        let point = match token.point {
            97 => 7,
            101 => 27,
            102 => 12,
            110 => 10,
            114 => 13,
            116 => 9,
            99 => {
                self.raw()
                    .ok_or_else(|| self.error("Illegal control escape sequence"))?
                    .point
                    ^ 64
            }
            48 => self.octal()?,
            78 if self.release >= 9 => self.character_name()?,
            120 => self.hex_escape()?,
            117 => self.unicode_escape()?,
            65..=90 | 97..=122 => {
                return Err(self.previous_error("Illegal/unsupported escape sequence"));
            }
            point => point,
        };
        if point > 0xffff {
            self.escaped_supplementary = self.cursor;
        }
        Ok(Atom::Rune(Set::literal(point, self.flags)))
    }

    fn grapheme_suffix(&mut self) -> Result<bool> {
        let start = self.cursor;
        if !self.take(b'{') || !self.take(b'g') {
            // A counted repetition can follow an ordinary word boundary.
            self.cursor = start;
            return Ok(false);
        }
        if !self.take(b'}') {
            return Err(self.error("Illegal/unsupported escape sequence"));
        }
        Ok(true)
    }

    fn character_name(&mut self) -> Result<u32> {
        if !self.take(b'{') {
            return Err(self.error("Illegal character name escape sequence"));
        }
        let start = self.cursor;
        while !self.take(b'}') {
            if self.next().is_none() {
                let message = "Unclosed character name escape sequence";
                return Err(if self.cursor == start {
                    self.error(message)
                } else {
                    self.previous_error(message)
                });
            }
        }
        // COMMENTS skips whitespace while scanning, but the name itself
        // includes every space between the braces.
        let name: String = self.tokens[start..self.cursor - 1]
            .iter()
            .map(|token| char::from_u32(token.point).unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        crate::java::character_names::named_code_point(&name, self.release)
            .map(|point| point as u32)
            .ok_or_else(|| self.previous_error(format!("Unknown character name [{name}]")))
    }

    fn property(&mut self, invert: bool) -> Result<Set> {
        let mut name = String::new();
        if self.take(b'{') {
            while !self.take(b'}') {
                let Some(token) = self.next() else {
                    return Err(self.previous_error("Unclosed character family"));
                };
                let Some(ch) = char::from_u32(token.point) else {
                    return Err(self.previous_error("Unknown character property name"));
                };
                name.push(ch);
            }
        } else {
            let ch = self
                .next()
                .and_then(|token| char::from_u32(token.point))
                .ok_or_else(|| self.error("Unknown character property name"))?;
            name.push(ch);
        }
        if name.is_empty() {
            return Err(self.previous_error("Empty character family"));
        }
        let set = super::unicode::named(&name, self.flags, self.release).ok_or_else(|| {
            let message = super::unicode::unknown(&name, self.release);
            self.previous_error(message)
        })?;
        Ok(if invert { set.negate() } else { set })
    }

    fn octal(&mut self) -> Result<u32> {
        let first = self
            .next()
            .filter(|token| (48..=55).contains(&token.point))
            .ok_or_else(|| self.previous_error("Illegal octal escape sequence"))?
            .point
            - 48;
        let mut point = first;
        for _ in 0..if first <= 3 { 2 } else { 1 } {
            let Some(next) = self.peek().filter(|token| (48..=55).contains(&token.point)) else {
                break;
            };
            self.cursor += 1;
            point = point * 8 + next.point - 48;
        }
        Ok(point)
    }

    fn hex_escape(&mut self) -> Result<u32> {
        if !self.take(b'{') {
            return self.hex_digits(2, "Illegal hexadecimal escape sequence");
        }
        let mut point = 0_u32;
        let start = self.cursor;
        while let Some(digit) = self.peek().and_then(hex_value) {
            self.cursor += 1;
            point = point * 16 + digit;
            if point > 0x10ffff {
                return Err(self.previous_error("Hexadecimal codepoint is too big"));
            }
        }
        if start == self.cursor || !self.take(b'}') {
            return Err(self.error("Unclosed hexadecimal escape sequence"));
        }
        Ok(point)
    }

    fn hex_digits(&mut self, count: usize, message: &'static str) -> Result<u32> {
        let mut value = 0;
        for _ in 0..count {
            let digit = self
                .next()
                .and_then(hex_value)
                .ok_or_else(|| self.previous_error(message))?;
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn unicode_escape(&mut self) -> Result<u32> {
        const ERROR: &str = "Illegal Unicode escape sequence";
        let high = self.hex_digits(4, ERROR)?;
        if (0xd800..=0xdbff).contains(&high) {
            let after_high = self.cursor;
            if self.take(b'\\') && self.take(b'u') {
                let low = self.hex_digits(4, ERROR)?;
                if (0xdc00..=0xdfff).contains(&low) {
                    return Ok(0x10000 + ((high - 0xd800) << 10) + low - 0xdc00);
                }
            }
            self.cursor = after_high;
        }
        Ok(high)
    }
}

fn hex_value(token: Token) -> Option<u32> {
    char::from_u32(token.point)?.to_digit(16)
}

pub fn line_terminator(point: u32, flags: i32) -> bool {
    point == 10 || flags & abi::UNIX_LINES == 0 && matches!(point, 13 | 0x85 | 0x2028 | 0x2029)
}
