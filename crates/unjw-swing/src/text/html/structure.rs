//! Build block and inline element ranges from HTMLReader events. Positions
//! are UTF-16 offsets after each event. The final newline belongs to the
//! document storage and does not have a corresponding input character.
#[derive(Debug)]
pub struct Entry<A> {
    pub parent: Option<usize>,
    pub index: usize,
    pub children: usize,
    pub name: String,
    pub start: i32,
    pub end: i32,
    pub attrs: Option<A>,
    pub inline: Vec<(String, Option<A>)>,
    pub newline: bool,
    pub closing: bool,
}
pub struct Structure<A> {
    entries: Vec<Entry<A>>,
    open: Vec<usize>,
    inline: Vec<(String, Option<A>)>,
    cursor: i32,
    body: bool,
    head: bool,
}
impl<A: Copy> Default for Structure<A> {
    fn default() -> Self {
        let mut t = Self {
            entries: vec![],
            open: vec![],
            inline: vec![],
            cursor: 0,
            body: false,
            head: false,
        };
        t.block("html", None);
        t
    }
}
fn paragraph(name: &str) -> bool {
    matches!(
        name,
        "p" | "p-implied" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "pre" | "dt"
    )
}
impl<A: Copy> Structure<A> {
    fn push(&mut self, name: &str, attrs: Option<A>, end: i32, leaf: bool, newline: bool) {
        let parent = self.open.last().copied();
        let index = if let Some(p) = parent {
            let i = self.entries[p].children;
            self.entries[p].children += 1;
            i
        } else {
            0
        };
        let id = self.entries.len();
        self.entries.push(Entry {
            parent,
            index,
            children: 0,
            name: name.into(),
            attrs,
            start: self.cursor,
            end,
            inline: if leaf && !newline {
                self.inline.clone()
            } else {
                vec![]
            },
            newline,
            closing: false,
        });
        if leaf {
            self.cursor = end;
        } else {
            self.open.push(id);
        }
    }
    fn block(&mut self, name: &str, attrs: Option<A>) {
        self.push(name, attrs, self.cursor, false, false);
    }
    fn current(&self) -> &str {
        self.open
            .last()
            .map_or("", |&p| self.entries[p].name.as_str())
    }
    fn leaf(&mut self, name: &str, attrs: Option<A>, end: i32, newline: bool) {
        if end <= self.cursor {
            return;
        }
        if !paragraph(self.current()) {
            self.block("p-implied", None);
        }
        self.push(name, attrs, end, true, newline);
    }
    fn close(&mut self) {
        if let Some(p) = self.open.pop() {
            self.entries[p].end = self.cursor;
        }
    }
    fn terminate(&mut self) {
        if paragraph(self.current()) {
            self.leaf("content", None, self.cursor.saturating_add(1), true);
            self.close();
        }
    }
    pub fn accept(&mut self, op: i32, name: &str, attrs: Option<A>, end: i32) {
        match (op, name) {
            (1, "html") => self.entries[0].attrs = attrs,
            (1, "head") => {
                self.head = true;
                self.block("head", attrs);
            }
            (1, "body") => {
                if !self.head && end > 0 {
                    self.block("head", None);
                    self.block("p-implied", None);
                    self.terminate();
                    self.close();
                }
                self.body = true;
                self.block("body", attrs);
            }
            (2, "head") => {
                if self.current() == "head" {
                    self.block("p-implied", None);
                }
                self.terminate();
                self.close();
            }
            (1 | 2, "title") if !self.body => {
                if end > self.cursor {
                    self.leaf("title", attrs, end, false);
                    self.entries.last_mut().unwrap().closing = op == 2;
                }
            }
            (1 | 2, "script" | "style") => {}
            (2, "html") => {}
            (0, _) => {
                if end > self.cursor {
                    self.leaf("content", attrs, end, false);
                }
            }
            (3, _) => self.leaf(name, attrs, end, false),
            (1, _) if paragraph(name) || super::Tag(name.into()).is_block() => {
                self.terminate();
                self.block(name, attrs);
            }
            (1, _) => self.inline.push((name.into(), attrs)),
            (2, _) => {
                if let Some(i) = self.inline.iter().rposition(|(key, _)| key == name) {
                    self.inline.truncate(i);
                } else if let Some(i) = self
                    .open
                    .iter()
                    .rposition(|&p| self.entries[p].name == name)
                {
                    self.terminate();
                    while self.open.len() > i {
                        self.close();
                    }
                }
            }
            _ => {}
        }
    }
    pub fn finish(mut self, len: i32) -> Vec<Entry<A>> {
        if !self.body && self.entries.len() == 1 {
            self.block("body", None);
            self.block("p", None);
        }
        if self.cursor <= len {
            if self.open.len() == 1 && self.body {
                if let Some(i) = self.entries.iter().rposition(|e| e.name == "body") {
                    self.open.push(i);
                }
            }
            self.leaf("content", None, len + 1, self.body);
        }
        while !self.open.is_empty() {
            self.close();
        }
        for e in &mut self.entries {
            e.start = e.start.min(len + 1);
            e.end = e.end.min(len + 1);
        }
        self.entries
    }
}
#[test]
fn paragraphs_and_embedded_style_ranges() {
    let mut t = Structure::default();
    for (op, tag, end) in [
        (1, "html", 0),
        (1, "head", 0),
        (2, "head", 0),
        (1, "body", 1),
        (1, "p", 1),
        (0, "", 7),
        (1, "b", 7),
        (0, "", 12),
        (2, "b", 12),
        (2, "p", 12),
        (1, "p", 12),
        (0, "", 16),
        (2, "p", 16),
        (2, "body", 16),
    ] {
        t.accept(op, tag, Some(42), end);
    }
    let nodes = t.finish(16);
    assert_eq!(nodes[0].children, 2);
    assert_eq!(nodes[4].name, "body");
    assert_eq!(nodes[4].children, 2);
    assert_eq!((nodes[5].start, nodes[5].end), (1, 13));
    assert_eq!(nodes[7].inline, [("b".into(), Some(42))]);
    assert_eq!((nodes[7].start, nodes[7].end), (7, 12));
    assert!(nodes.last().unwrap().newline);
    assert_eq!(nodes.last().unwrap().end, 17);
}
