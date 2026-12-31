use super::*;

enum Token {
    Many,
    One,
    Literal(char),
    Set(bool, Vec<char>),
}
struct Glob {
    pattern: String,
    tokens: Vec<Token>,
}
impl Glob {
    fn parse(pattern: &str, windows: bool) -> Option<Self> {
        let source = if windows && pattern.ends_with("*.*") {
            &pattern[..pattern.len() - 2]
        } else {
            pattern
        };
        let mut tokens = vec![];
        let mut chars = source.chars().peekable();
        while let Some(c) = chars.next() {
            tokens.push(match c {
                '*' => Token::Many,
                '?' => Token::One,
                '[' if !windows => {
                    let invert = chars.next_if(|c| matches!(c, '!' | '^')).is_some();
                    let mut set = vec![chars.next()?];
                    loop {
                        let item = chars.next()?;
                        if item == ']' {
                            break;
                        }
                        set.push(item)
                    }
                    Token::Set(invert, set)
                }
                '\\' if !windows => Token::Literal(
                    chars
                        .next_if(|c| "*?[]".contains(*c) || (*c == '~' && tokens.is_empty()))
                        .unwrap_or(c),
                ),
                _ => Token::Literal(c),
            });
        }
        Some(Self {
            pattern: pattern.into(),
            tokens,
        })
    }
    fn matches(&self, name: &str) -> bool {
        // Each position records whether the preceding tokens match that prefix.
        let name: Vec<char> = name.chars().collect();
        let mut active = vec![false; name.len() + 1];
        active[0] = true;
        for token in &self.tokens {
            if matches!(token, Token::Many) {
                for i in 0..name.len() {
                    active[i + 1] |= active[i] && !line_end(name[i]);
                }
            } else {
                for (i, c) in name.iter().enumerate().rev() {
                    active[i + 1] = active[i]
                        && match token {
                            Token::One => !line_end(*c),
                            Token::Literal(ch) => ch.eq_ignore_ascii_case(c),
                            Token::Set(invert, chars) => {
                                *invert != chars.iter().any(|ch| ch.eq_ignore_ascii_case(c))
                            }
                            Token::Many => unreachable!(),
                        };
                }
                active[0] = false;
            }
        }
        active[name.len()]
    }
}
fn line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}
impl FileFilter for Glob {
    fn description(&self) -> Option<&str> {
        Some(&self.pattern)
    }
    fn accept(&self, file: &Path, directory: bool) -> bool {
        directory
            || file
                .file_name()
                .is_some_and(|f| self.matches(&f.to_string_lossy()))
    }
}

pub(super) struct Active {
    filter: Rc<dyn FileFilter>,
    previous: Option<Rc<dyn FileFilter>>,
}
impl BasicFileChooserUI {
    pub(super) fn reset_glob<F: FileSystemView>(&self, c: &mut JFileChooser<F>) {
        if let Some(active) = self.glob.take()
            && c.file_filter()
                .is_some_and(|current| Rc::ptr_eq(current, &active.filter))
        {
            c.set_file_filter(active.previous);
            c.remove_choosable_file_filter(&active.filter);
        }
    }
    pub(super) fn apply_glob<F: FileSystemView>(
        &self,
        c: &mut JFileChooser<F>,
        path: &Path,
    ) -> bool {
        let Some(pattern) = path.file_name().and_then(|s| s.to_str()) else {
            return false;
        };
        let windows = cfg!(windows);
        if !pattern.contains(['*', '?']) && (windows || !pattern.contains('[')) {
            return false;
        }
        let Some(glob) = Glob::parse(pattern, windows) else {
            return false;
        };
        c.set_current_directory(path.parent().map(Path::to_owned));
        let previous = c.file_filter().cloned();
        let filter: Rc<dyn FileFilter> = Rc::new(glob);
        self.glob.replace(Some(Active {
            filter: filter.clone(),
            previous,
        }));
        c.set_file_filter(None);
        c.set_file_filter(Some(filter));
        self.rescan_current_directory(c);
        true
    }
}
#[test]
fn chooser_patterns() {
    assert!(Glob::parse("*.*", true).unwrap().matches("README"));
    assert!(!Glob::parse("*.*", false).unwrap().matches("README"));
    assert!(Glob::parse("[!x]?*.TXT", false).unwrap().matches("ab.txt"));
    assert!(!Glob::parse("[!x]?*.TXT", false).unwrap().matches("Xb.txt"));
    assert!(Glob::parse(r"a\*b", false).unwrap().matches("a*b"));
    assert!(Glob::parse("[abc", false).is_none());
}
