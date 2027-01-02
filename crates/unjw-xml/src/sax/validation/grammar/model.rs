//! A streaming content-model matcher keeps only the active positions.

use std::io;

use super::{invalid_declaration, unsupported};

pub(in super::super) struct Matcher {
    states: Vec<State>,
    start: usize,
    finish: usize,
}

#[derive(Default)]
struct State {
    epsilon: Vec<usize>,
    child: Option<(String, usize)>,
}

#[derive(Clone, Copy)]
struct Fragment {
    start: usize,
    finish: usize,
}

struct Compiler<'a> {
    input: &'a str,
    states: Vec<State>,
}

impl Matcher {
    pub(super) fn parse(input: &str) -> io::Result<Self> {
        let mut compiler = Compiler {
            input,
            states: Vec::new(),
        };
        let root = compiler.expression(0)?;
        if !compiler.input.is_empty() {
            return Err(invalid_declaration());
        }
        Ok(Self {
            states: compiler.states,
            start: root.start,
            finish: root.finish,
        })
    }

    pub(in super::super) fn start(&self) -> Vec<usize> {
        self.reachable([self.start])
    }

    pub(in super::super) fn advance(&self, states: &[usize], name: &str) -> Vec<usize> {
        self.reachable(states.iter().filter_map(|&state| {
            let (child, next) = self.states[state].child.as_ref()?;
            (child == name).then_some(*next)
        }))
    }

    pub(in super::super) fn accepts(&self, states: &[usize]) -> bool {
        states.contains(&self.finish)
    }

    fn reachable(&self, initial: impl IntoIterator<Item = usize>) -> Vec<usize> {
        let mut visited = vec![false; self.states.len()];
        let mut remaining: Vec<_> = initial.into_iter().collect();
        let mut positions = Vec::new();
        while let Some(state) = remaining.pop() {
            if std::mem::replace(&mut visited[state], true) {
                continue;
            }
            let entry = &self.states[state];
            remaining.extend(&entry.epsilon);
            if state == self.finish || entry.child.is_some() {
                positions.push(state);
            }
        }
        positions
    }
}

impl Compiler<'_> {
    fn expression(&mut self, depth: usize) -> io::Result<Fragment> {
        if depth >= 64 {
            return Err(unsupported(
                "SAX DTD content model nesting exceeds the supported depth",
            ));
        }
        let expression = if self.eat('(') {
            let first = self.expression(depth + 1)?;
            let group = if self.eat(',') {
                let mut finish = first.finish;
                loop {
                    let next = self.expression(depth + 1)?;
                    self.jump(finish, next.start);
                    finish = next.finish;
                    if !self.eat(',') {
                        break;
                    }
                }
                Fragment {
                    start: first.start,
                    finish,
                }
            } else if self.eat('|') {
                let choice = self.fragment();
                self.jump(choice.start, first.start);
                self.jump(first.finish, choice.finish);
                loop {
                    let next = self.expression(depth + 1)?;
                    self.jump(choice.start, next.start);
                    self.jump(next.finish, choice.finish);
                    if !self.eat('|') {
                        break;
                    }
                }
                choice
            } else {
                first
            };
            if !self.eat(')') {
                return Err(invalid_declaration());
            }
            group
        } else {
            let end = self
                .input
                .find(['(', ')', ',', '|', '?', '*', '+'])
                .unwrap_or(self.input.len());
            if end == 0 {
                return Err(invalid_declaration());
            }
            let name = self.input[..end].to_owned();
            self.input = &self.input[end..];
            let element = self.fragment();
            self.states[element.start].child = Some((name, element.finish));
            element
        };
        let optional = self.input.starts_with(['?', '*']);
        let repeat = self.input.starts_with(['*', '+']);
        if !(optional || repeat) {
            return Ok(expression);
        }
        self.input = &self.input[1..];
        let wrapped = self.fragment();
        self.jump(wrapped.start, expression.start);
        self.jump(expression.finish, wrapped.finish);
        if optional {
            self.jump(wrapped.start, wrapped.finish);
        }
        if repeat {
            self.jump(expression.finish, expression.start);
        }
        Ok(wrapped)
    }

    fn fragment(&mut self) -> Fragment {
        let start = self.states.len();
        self.states.extend([State::default(), State::default()]);
        Fragment {
            start,
            finish: start + 1,
        }
    }

    fn jump(&mut self, from: usize, to: usize) {
        self.states[from].epsilon.push(to);
    }

    fn eat(&mut self, token: char) -> bool {
        let Some(rest) = self.input.strip_prefix(token) else {
            return false;
        };
        self.input = rest;
        true
    }
}
