use super::*;

fn scan(source: &str, release: JavaVersion) -> Tokenization {
    tokenize(&source.encode_utf16().collect::<Vec<_>>(), release)
}

#[test]
fn escapes_preserve_raw_token_boundaries() {
    let lexed = scan(r"\u0061\u003e\uu003e=", JavaVersion::Java25);
    assert!(lexed.diagnostics.is_empty());
    let [name, shift, eof] = lexed.tokens.as_slice() else {
        panic!("expected a name, a shift assignment and EOF");
    };
    assert_eq!(name.kind, TokenKind::Identifier("a".into()));
    assert_eq!(name.span, Span { start: 0, end: 6 });
    assert_eq!(shift.kind, TokenKind::Symbol(Symbol::ShiftRightAssign));
    assert_eq!(lexed.text(shift), &[b'>' as u16, b'>' as u16, b'=' as u16]);
    assert_eq!(lexed.raw_offset(shift, 0), Some(6));
    assert_eq!(lexed.raw_offset(shift, 1), Some(12));
    assert_eq!(lexed.raw_offset(shift, 2), Some(19));
    assert_eq!(lexed.raw_offset(shift, 3), Some(20));
    assert_eq!(lexed.raw_offset(shift, 4), None);
    assert_eq!(eof.span, Span { start: 20, end: 20 });
}

#[test]
fn unicode_translation_precedes_lexing() {
    let lexed = scan(
        r#"\u002f\u002f ignore \u000a cl\u0061ss a\u0000b \uD801\uDC00 "\\u006e" "\\\u006e" "\u005cn" "\u005c\u005c" '\uD800'"#,
        JavaVersion::Java25,
    );
    assert!(lexed.diagnostics.is_empty());
    assert_eq!(lexed.comments[0].kind, CommentKind::Line);
    let kinds: Vec<_> = lexed.tokens.into_iter().map(|token| token.kind).collect();
    assert_eq!(
        kinds,
        [
            TokenKind::Keyword(Keyword::Class),
            TokenKind::Identifier("ab".into()),
            TokenKind::Identifier("\u{10400}".into()),
            TokenKind::String("\\u006e".encode_utf16().collect()),
            TokenKind::String(vec![b'\\' as u16, b'n' as u16]),
            TokenKind::String(vec![b'\n' as u16]),
            TokenKind::String(vec![b'\\' as u16]),
            TokenKind::Character(0xd800),
            TokenKind::End,
        ],
    );
}

#[test]
fn keeps_numeric_spelling_until_literal_attribution() {
    let lexed = scan(
        "0xFFFF_FFFFL 0b1_01 0_377 0129.5D .5e-2f 0x.8p+2F -2147483648",
        JavaVersion::Java25,
    );
    assert!(lexed.diagnostics.is_empty());
    let numbers: Vec<_> = lexed
        .tokens
        .iter()
        .filter_map(|token| match &token.kind {
            TokenKind::Number(number) => {
                Some((number.kind, number.radix, number.spelling.as_str()))
            }
            _ => None,
        })
        .collect();
    use NumberKind::*;
    assert_eq!(
        numbers,
        [
            (Long, 16, "0xFFFFFFFFL"),
            (Int, 2, "0b101"),
            (Int, 8, "0377"),
            (Double, 10, "0129.5D"),
            (Float, 10, ".5e-2f"),
            (Float, 16, "0x.8p+2F"),
            (Int, 10, "2147483648"),
        ],
    );
    assert_eq!(lexed.tokens[6].kind, TokenKind::Symbol(Symbol::Minus));
}

#[test]
fn text_blocks_remove_incidental_space_before_decoding_escapes() {
    let source = "\"\"\" \t\r\n    First\\s  \r\n      second \\\r\n    joined\r\n    \"\"\"";
    let lexed = scan(source, JavaVersion::Java17);
    assert!(lexed.diagnostics.is_empty());
    assert_eq!(
        lexed.tokens[0].kind,
        TokenKind::TextBlock("First \n  second joined\n".encode_utf16().collect()),
    );
    let older = scan(source, JavaVersion::Java11);
    assert_eq!(
        older.diagnostics[0].kind,
        DiagnosticKind::TextBlocksUnavailable
    );
}

#[test]
fn keeps_documentation_comment_runs_for_the_selected_jdk() {
    let source = "/// Heading\r\n /// Detail\r\n\r\n/// Separate\r\n/**/ /** Named */ record Name";
    let lexed = scan(source, JavaVersion::Java25);
    assert!(lexed.diagnostics.is_empty());
    assert_eq!(
        lexed
            .comments
            .iter()
            .map(|comment| comment.kind)
            .collect::<Vec<_>>(),
        [
            CommentKind::MarkdownDocumentation,
            CommentKind::MarkdownDocumentation,
            CommentKind::Block,
            CommentKind::Documentation,
        ],
    );
    assert_eq!(
        lexed.comments[0].span.end,
        "/// Heading\r\n /// Detail".len()
    );
    assert_eq!(lexed.tokens[0].kind, TokenKind::Identifier("record".into()));
    let older = scan(source, JavaVersion::Java21);
    assert_eq!(older.comments.len(), 5);
    assert_eq!(older.comments[0].kind, CommentKind::Line);
}

#[test]
fn reports_errors_and_resumes_scanning() {
    let lexed = scan(
        r#"0x_1 9e+ .. "\z" '' '😀' \u00x1 class"#,
        JavaVersion::Java25,
    );
    assert_eq!(
        lexed
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.kind)
            .collect::<Vec<_>>(),
        [
            DiagnosticKind::IllegalUnderscore,
            DiagnosticKind::MalformedFloatingPoint,
            DiagnosticKind::IllegalDot,
            DiagnosticKind::IllegalEscape,
            DiagnosticKind::EmptyCharacter,
            DiagnosticKind::InvalidCharacterLength,
            DiagnosticKind::MalformedUnicodeEscape,
        ],
    );
    assert_eq!(
        lexed.tokens[lexed.tokens.len() - 2].kind,
        TokenKind::Keyword(Keyword::Class)
    );
    assert_eq!(lexed.tokens.last().unwrap().kind, TokenKind::End);
}

#[test]
fn comment_terminators_match_whole_utf16_units() {
    let lexed = scan(
        "// \u{010a}\u{0a00} ignore\\u000a/* \u{012a}/ \u{2a00}/ **/class A {}",
        JavaVersion::Java25,
    );
    assert!(lexed.diagnostics.is_empty());
    assert_eq!(lexed.comments.len(), 2);
    assert_eq!(lexed.tokens[0].kind, TokenKind::Keyword(Keyword::Class));
    let broken = scan("/* \u{012a}/ *", JavaVersion::Java25);
    assert_eq!(broken.diagnostics[0].kind, DiagnosticKind::UnclosedComment);
}
