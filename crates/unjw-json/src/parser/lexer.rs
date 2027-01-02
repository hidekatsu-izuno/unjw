//! Incremental JSON lexing in Java UTF-16 coordinates.

#[derive(Clone, Copy, Debug)]
pub(super) struct Position {
    pub line: i64,
    pub column: i64,
    pub offset: i64,
    cr: bool,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            line: 1,
            column: 1,
            offset: 0,
            cr: false,
        }
    }
}

impl Position {
    fn advance(&mut self, unit: u16) {
        self.offset += 1;
        match unit {
            13 => {
                self.line += 1;
                self.column = 1;
            }
            10 => {
                self.line += i64::from(!self.cr);
                self.column = 1;
            }
            _ => self.column += 1,
        }
        self.cr = unit == 13;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Object,
    EndObject,
    Array,
    EndArray,
    Colon,
    Comma,
    String,
    Number,
    True,
    False,
    Null,
}

pub(super) struct Token {
    pub kind: Kind,
    pub text: Vec<u16>,
}

impl Token {
    fn item(kind: Kind) -> Self {
        Self {
            kind,
            text: Vec::new(),
        }
    }
}

pub(super) enum Step {
    Token(Token),
    More,
    End,
    Invalid(Position),
}

#[derive(Default)]
enum State {
    #[default]
    Empty,
    String {
        text: Vec<u16>,
        escape: Escape,
    },
    Number {
        text: Vec<u16>,
        phase: Number,
    },
    Word {
        expect: &'static [u8],
        consumed: usize,
        kind: Kind,
    },
}

#[derive(Default)]
enum Escape {
    #[default]
    Plain,
    Marker,
    Hex {
        remaining: u8,
        value: u16,
    },
}

#[derive(Clone, Copy)]
enum Number {
    Minus,
    Zero,
    Integer,
    Dot,
    Fraction,
    Exponent,
    ExponentSign,
    Power,
}

enum NumberStep {
    Consume(Number),
    Finish,
    Invalid,
}

impl Number {
    fn read(self, unit: Option<u16>) -> NumberStep {
        use Number::*;
        use NumberStep::*;
        let digit = unit.is_some_and(|part| (48..=57).contains(&part));
        let exponent = matches!(unit, Some(69 | 101));
        match self {
            Minus if unit == Some(48) => Consume(Zero),
            Minus if digit => Consume(Integer),
            Integer if digit => Consume(Integer),
            Zero | Integer if unit == Some(46) => Consume(Dot),
            Zero | Integer | Fraction if exponent => Consume(Exponent),
            Dot | Fraction if digit => Consume(Fraction),
            Exponent if matches!(unit, Some(43 | 45)) => Consume(ExponentSign),
            Exponent | ExponentSign | Power if digit => Consume(Power),
            Zero | Integer | Fraction | Power => Finish,
            _ => Invalid,
        }
    }
}

#[derive(Default)]
pub(super) struct Lexer {
    pub input: Vec<u16>,
    pub eof: bool,
    cursor: usize,
    position: Position,
    last: Position,
    state: State,
}

impl Lexer {
    pub fn position(&self) -> Position {
        self.position
    }

    pub fn last(&self) -> Position {
        self.last
    }

    pub fn compact(&mut self) {
        self.input.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn release(&mut self) {
        self.input = Vec::new();
        self.cursor = 0;
        self.state = State::Empty;
        self.eof = true;
    }

    fn consume(&mut self, unit: u16) {
        self.cursor += 1;
        self.last = self.position;
        self.position.advance(unit);
    }

    pub fn token(&mut self) -> Step {
        use self::{Kind as K, State as S};
        loop {
            let current = self.input.get(self.cursor).copied();
            if current.is_none() && !self.eof {
                return Step::More;
            }
            match std::mem::take(&mut self.state) {
                S::Empty => {
                    let Some(unit) = current else {
                        return Step::End;
                    };
                    self.consume(unit);
                    let kind = match unit {
                        9 | 10 | 13 | 32 => continue,
                        123 => K::Object,
                        125 => K::EndObject,
                        91 => K::Array,
                        93 => K::EndArray,
                        58 => K::Colon,
                        44 => K::Comma,
                        34 => {
                            self.state = S::String {
                                text: Vec::new(),
                                escape: Escape::Plain,
                            };
                            continue;
                        }
                        45 | 48..=57 => {
                            let phase = match unit {
                                45 => Number::Minus,
                                48 => Number::Zero,
                                _ => Number::Integer,
                            };
                            self.state = S::Number {
                                text: vec![unit],
                                phase,
                            };
                            continue;
                        }
                        116 | 102 | 110 => {
                            let (expect, kind) = match unit {
                                116 => (b"true".as_slice(), K::True),
                                102 => (b"false".as_slice(), K::False),
                                _ => (b"null".as_slice(), K::Null),
                            };
                            self.state = S::Word {
                                expect,
                                consumed: 1,
                                kind,
                            };
                            continue;
                        }
                        _ => return Step::Invalid(self.last),
                    };
                    return Step::Token(Token::item(kind));
                }
                S::Word {
                    expect,
                    consumed,
                    kind,
                } => {
                    let Some(unit) = current else {
                        return Step::Invalid(self.position);
                    };
                    self.consume(unit);
                    if unit != u16::from(expect[consumed]) {
                        return Step::Invalid(self.last);
                    }
                    if consumed + 1 == expect.len() {
                        return Step::Token(Token::item(kind));
                    }
                    self.state = S::Word {
                        expect,
                        consumed: consumed + 1,
                        kind,
                    };
                }
                S::String { mut text, escape } => {
                    let Some(unit) = current else {
                        return Step::Invalid(self.position);
                    };
                    self.consume(unit);
                    let escape = match escape {
                        Escape::Plain => match unit {
                            34 => {
                                return Step::Token(Token {
                                    kind: K::String,
                                    text,
                                });
                            }
                            92 => Escape::Marker,
                            0..=31 => return Step::Invalid(self.last),
                            _ => {
                                text.push(unit);
                                Escape::Plain
                            }
                        },
                        Escape::Marker => match unit {
                            117 => Escape::Hex {
                                remaining: 4,
                                value: 0,
                            },
                            _ => {
                                text.push(match unit {
                                    34 | 47 | 92 => unit,
                                    98 => 8,
                                    102 => 12,
                                    110 => 10,
                                    114 => 13,
                                    116 => 9,
                                    _ => return Step::Invalid(self.last),
                                });
                                Escape::Plain
                            }
                        },
                        Escape::Hex { remaining, value } => {
                            let digit = match unit {
                                48..=57 => unit - 48,
                                65..=70 => unit - 55,
                                97..=102 => unit - 87,
                                _ => return Step::Invalid(self.last),
                            };
                            let value = (value << 4) | digit;
                            if remaining == 1 {
                                text.push(value);
                                Escape::Plain
                            } else {
                                Escape::Hex {
                                    remaining: remaining - 1,
                                    value,
                                }
                            }
                        }
                    };
                    self.state = S::String { text, escape };
                }
                S::Number { mut text, phase } => match phase.read(current) {
                    NumberStep::Consume(phase) => {
                        let unit = current.expect("consumed number unit");
                        self.consume(unit);
                        text.push(unit);
                        self.state = S::Number { text, phase };
                    }
                    NumberStep::Finish => {
                        return Step::Token(Token {
                            kind: K::Number,
                            text,
                        });
                    }
                    NumberStep::Invalid => return Step::Invalid(self.position),
                },
            }
        }
    }
}
