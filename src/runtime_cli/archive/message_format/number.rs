//! Decimal pattern formatting with the selected OpenJDK release's locale data.

mod compact;

use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{LazyLock, OnceLock},
};

use super::pattern::Error;
use unjw::wasm::archive_runtime::{big_decimal::Rounding, decimal_format::Field};

// Keep one byte range during rendering. Only the selected field needs UTF-16
// offsets, and only its first occurrence is reported by FieldPosition.
pub(super) struct Position {
    selector: i32,
    fields: Vec<(usize, usize, usize)>,
    span: Option<(usize, usize)>,
    // Java digits are individual UTF-16 units. Keep byte positions only for
    // digits that cannot be represented by a scalar in the temporary String.
    surrogates: Vec<(usize, u16)>,
}

impl Position {
    pub(super) fn new(selector: i32) -> Self {
        Self {
            selector,
            fields: Vec::new(),
            span: None,
            surrogates: Vec::new(),
        }
    }

    fn push_digit(&mut self, text: &mut String, zero: u16, byte: u8) {
        let unit = zero.wrapping_add(u16::from(byte - b'0'));
        if let Some(ch) = char::from_u32(u32::from(unit)) {
            text.push(ch);
        } else {
            self.surrogates.push((text.len(), unit));
            text.push(char::REPLACEMENT_CHARACTER);
        }
    }

    pub(super) fn units(&self, text: &str) -> Vec<u16> {
        if self.surrogates.is_empty() {
            return text.encode_utf16().collect();
        }
        let mut units = Vec::with_capacity(text.len());
        let mut start = 0;
        for &(offset, unit) in &self.surrogates {
            units.extend(text[start..offset].encode_utf16());
            units.push(unit);
            start = offset + char::REPLACEMENT_CHARACTER.len_utf8();
        }
        units.extend(text[start..].encode_utf16());
        units
    }

    fn record(&mut self, field: Field, begin: usize, end: usize) {
        if self.selector == -2 && begin < end {
            self.fields.push((field as usize + 1, begin, end));
        }
        if self.selector == field as i32 && self.span.is_none() {
            self.span = Some((begin, end));
        }
    }

    pub(super) fn all() -> Self {
        Self::new(-2)
    }

    pub(super) fn spans(self, text: &str) -> impl Iterator<Item = (usize, i32, i32)> {
        self.fields.into_iter().map(move |(field, start, end)| {
            let offset = |i| text[..i].encode_utf16().count() as i32;
            (field, offset(start), offset(end))
        })
    }

    pub(super) fn indices(&self, text: &str) -> (i32, i32) {
        let Some((begin, end)) = self.span else {
            return (-1, -1);
        };
        if text[..end].is_ascii() {
            return (begin as i32, end as i32);
        }
        let offset = text[..begin].encode_utf16().count() as i32;
        (
            offset,
            offset + text[begin..end].encode_utf16().count() as i32,
        )
    }
}

pub(super) enum Style {
    Number,
    Integer,
    Currency,
    Percent,
    Compact(bool),
    Custom(Box<Decimal>, String),
}

impl Style {
    pub fn keyword(&self) -> Option<&str> {
        match self {
            Self::Number => None,
            Self::Integer => Some("integer"),
            Self::Currency => Some("currency"),
            Self::Percent => Some("percent"),
            Self::Compact(false) => Some("compact_short"),
            Self::Compact(true) => Some("compact_long"),
            Self::Custom(_, pattern) => Some(pattern),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    pub fn as_float(self) -> f64 {
        match self {
            Self::Int(value) => value as f64,
            Self::Float(value) => value,
        }
    }
}

pub(super) struct Symbols {
    locale: (i32, &'static str),
    zero: u16,
    digit: u16,
    decimal: char,
    grouping: char,
    monetary_decimal: char,
    percent: char,
    permille: char,
    minus: Cow<'static, str>,
    currency: Cow<'static, str>,
    currency_code: Cow<'static, str>,
    nan: Cow<'static, str>,
    infinity: Cow<'static, str>,
    exponent: Cow<'static, str>,
    public_minus: u16,
    pattern_separator: u16,
    monetary_grouping: u16,
    patterns: [&'static str; 4],
    styles: [OnceLock<Box<Decimal>>; 4],
}

impl Symbols {
    // Resolve Unicode "nu" against the same release and fallback locale
    // selected for currency, text and the default number patterns.
    pub(super) fn numbering_characters(&self, numbering: Option<&str>) -> [u16; 10] {
        use std::{collections::HashMap, sync::LazyLock};
        type Key = (i32, &'static str, &'static str);
        static DATA: LazyLock<HashMap<Key, [u16; 9]>> = LazyLock::new(|| {
            static TEXT: OnceLock<String> = OnceLock::new();
            TEXT.get_or_init(|| {
                crate::runtime_cli::archive::release_data::read_runtime_table(
                    "decimal-numbering.tsv",
                )
            })
            .lines()
                .map(|row| {
                    let mut cols = row.split('\t');
                    let release = cols.next().unwrap().parse().unwrap();
                    let key = (release, cols.next().unwrap(), cols.next().unwrap());
                    let values = cols.next().unwrap().encode_utf16().collect::<Vec<_>>();
                    (key, values.try_into().expect("decimal symbol row"))
                })
                .collect()
        });
        let mut chars = self.characters();
        if let Some(nu) = numbering
            && let Some(values) = DATA.get(&(self.locale.0, nu, self.locale.1))
                .or_else(|| DATA.get(&(self.locale.0, nu, "und")))
        {
            // CLDR aliases the other supported numbering systems' symbols
            // to latn in the requested locale. Only the digits come from
            // the root numbering row (JDK-8190402).
            chars[0] = values[0];
            let symbols = if matches!(nu, "arab" | "arabext") {
                values
            } else if self.zero == u16::from(b'0') {
                // The locale already has Latin symbols, even in Java 8
                // where the numbering table only contains the root row.
                return chars;
            } else {
                DATA.get(&(self.locale.0, "latn", self.locale.1))
                    .unwrap_or(values)
            };
            if chars[9] == chars[1] {
                chars[9] = symbols[1];
            }
            chars[1..9].copy_from_slice(&symbols[1..]);
        }
        chars
    }

    pub(super) fn characters(&self) -> [u16; 10] {
        [
            self.zero,
            self.grouping as u16,
            self.decimal as u16,
            self.permille as u16,
            self.percent as u16,
            self.digit,
            self.pattern_separator,
            self.public_minus,
            self.monetary_decimal as u16,
            self.monetary_grouping,
        ]
    }

    pub(super) fn texts(&self) -> [&str; 5] {
        [
            self.infinity.as_ref(),
            self.nan.as_ref(),
            self.currency.as_ref(),
            self.currency_code.as_ref(),
            self.exponent.as_ref(),
        ]
    }

    pub(super) fn with_public(&self, characters: [u16; 10], texts: &[Option<Vec<u16>>; 5]) -> Self {
        let symbol = |slot| {
            char::from_u32(u32::from(characters[slot])).unwrap_or(char::REPLACEMENT_CHARACTER)
        };
        let text = |slot: usize| {
            Cow::Owned(
                texts[slot]
                    .as_deref()
                    .map_or_else(|| "null".into(), String::from_utf16_lossy),
            )
        };
        Self {
            locale: self.locale,
            zero: characters[0],
            digit: characters[5],
            grouping: symbol(1),
            decimal: symbol(2),
            permille: symbol(3),
            percent: symbol(4),
            pattern_separator: characters[6],
            public_minus: characters[7],
            monetary_decimal: symbol(8),
            monetary_grouping: characters[9],
            minus: if characters[7] == self.public_minus {
                self.minus.clone()
            } else {
                Cow::Owned(symbol(7).to_string())
            },
            currency: text(2),
            currency_code: text(3),
            nan: text(1),
            infinity: text(0),
            exponent: text(4),
            patterns: self.patterns,
            styles: std::array::from_fn(|_| OnceLock::new()),
        }
    }

    pub(super) fn number_pattern(&self, style: i32) -> Option<&'static str> {
        self.patterns
            .get(usize::try_from(style).ok()?.checked_sub(1)?)
            .copied()
    }

    pub(super) fn formatter(&self) -> (char, char, char, usize) {
        (
            char::from_u32(u32::from(self.zero)).unwrap_or(char::REPLACEMENT_CHARACTER),
            self.decimal,
            self.grouping,
            self.decimal(&Style::Number).grouping,
        )
    }
    pub(super) fn decimal<'a>(&'a self, style: &'a Style) -> &'a Decimal {
        let index = match style {
            Style::Number => 0,
            Style::Integer => 1,
            Style::Currency => 2,
            Style::Percent => 3,
            Style::Compact(long) => {
                return Decimal::compact_template(self, *long)
                    .expect("Java 25 compact data includes the root locale");
            }
            Style::Custom(decimal, _) => return decimal,
        };
        self.styles[index].get_or_init(|| {
            let pattern = self.patterns[index];
            Box::new(Decimal::compile(pattern).unwrap_or_else(|error| {
                panic!("invalid OpenJDK decimal pattern {pattern:?}: {error:?}")
            }))
        })
    }

    pub fn format(&self, style: &Style, value: Number) -> String {
        self.decimal(style).format(self, value)
    }

    pub fn parse(&self, style: &Style, value: &[u16]) -> Option<(Number, usize)> {
        let (Parsed::Primitive(value), consumed) =
            self.decimal(style)
                .parse(self, value, matches!(style, Style::Integer), false)?
        else {
            return None;
        };
        Some((value, consumed))
    }
}

type Locales = HashMap<&'static str, Symbols>;

static SYMBOLS: LazyLock<HashMap<i32, Locales>> = LazyLock::new(|| {
    // Older formatting data stores the complete minus affix, which differs from
    // the public char field when the locale adds directionality marks.
    let extra: HashMap<(i32, &str), [u16; 3]> =
        include_str!(concat!(env!("UNJW_LOCALE_DIR"), "/decimal-symbols-extra.tsv"))
            .lines()
            .map(|row| {
                let mut fields = row.split('\t');
                let release = fields.next().unwrap().parse().expect("JDK release");
                let locale = fields.next().unwrap();
                let values = std::array::from_fn(|_| {
                    fields.next().unwrap().parse().expect("decimal symbol")
                });
                ((release, locale), values)
            })
            .collect();
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        crate::runtime_cli::archive::release_data::read_runtime_table("decimal-formats.tsv")
    })
    .lines()
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let [
                release,
                locale,
                chars,
                minus,
                currency,
                currency_code,
                nan,
                infinity,
                number,
                integer,
                currency_pattern,
                percent_pattern,
                exponent,
            ] = fields.as_slice()
            else {
                panic!("invalid OpenJDK decimal data row");
            };
            let chars: [char; 6] = chars
                .chars()
                .collect::<Vec<_>>()
                .try_into()
                .expect("decimal symbols");
            let release = release.parse().expect("JDK release");
            let [public_minus, pattern_separator, monetary_grouping] = extra
                .get(&(release, *locale))
                .copied()
                .unwrap_or([b'-'.into(), b';'.into(), chars[2] as u16]);
            (
                (release, *locale),
                Symbols {
                    locale: (release, locale),
                    zero: chars[0] as u16,
                    digit: b'#'.into(),
                    decimal: chars[1],
                    grouping: chars[2],
                    monetary_decimal: chars[3],
                    percent: chars[4],
                    permille: chars[5],
                    minus: Cow::Borrowed(minus),
                    currency: Cow::Borrowed(currency),
                    currency_code: Cow::Borrowed(currency_code),
                    nan: Cow::Borrowed(nan),
                    infinity: Cow::Borrowed(infinity),
                    exponent: Cow::Borrowed(exponent),
                    public_minus,
                    pattern_separator,
                    monetary_grouping,
                    patterns: [number, integer, currency_pattern, percent_pattern],
                    styles: std::array::from_fn(|_| OnceLock::new()),
                },
            )
        })
        .fold(
            HashMap::new(),
            |mut releases, ((release, locale), symbols)| {
                releases
                    .entry(release)
                    .or_insert_with(HashMap::new)
                    .insert(locale, symbols);
                releases
            },
        )
});

pub(super) fn symbols(release: i32, locale: &[String; 4]) -> &'static Symbols {
    let [language, script, region, variant] = locale;
    let language = match language.as_str() {
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        "" => "und",
        other => other,
    };
    let tag = |parts: &[&str]| {
        parts
            .iter()
            .copied()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    };
    // Locale's legacy Thai and Japanese variants are indexed by their
    // language tags, including the Unicode extension and x-lvariant.
    let variant = match (language, region.as_str(), variant.as_str()) {
        ("ja", "JP", "JP") => "u-ca-japanese-x-lvariant-JP",
        ("th", "TH", "TH") => "u-nu-thai-x-lvariant-TH",
        _ => variant.as_str(),
    };
    let options = [
        tag(&[language, script, region, variant]),
        tag(&[language, script, region]),
        tag(&[language, script]),
        tag(&[language, region]),
    ];
    let locales = &SYMBOLS[&release];
    options
        .iter()
        .map(String::as_str)
        .chain([language, "und"])
        .find_map(|locale| locales.get(locale))
        .expect("decimal data for the selected JDK release")
}

#[derive(Clone, Default, PartialEq)]
struct Affix {
    before: Vec<AffixPart>,
    after: Vec<AffixPart>,
}

#[derive(Clone, Copy, PartialEq)]
enum AffixPart {
    Text(char),
    Currency(bool),
    Percent,
    Permille,
    Minus,
}

pub(super) enum Parsed {
    Primitive(Number),
    Exact(String, u32),
}

#[derive(Clone)]
pub(super) struct Decimal {
    compact: Option<std::sync::Arc<compact::Compact>>,
    rounding: Rounding,
    max_integer: usize,
    grouping_used: bool,
    positive: Affix,
    negative: Option<Affix>,
    min_integer: usize,
    integer_digits: usize,
    min_fraction: usize,
    max_fraction: usize,
    grouping: usize,
    exponent_digits: usize,
    decimal_always: bool,
    monetary: bool,
    multiplier: i32,
    strict: bool,
}

impl Decimal {
    pub fn compile(pattern: &str) -> Result<Self, Error> {
        Self::compile_tokens(tokens(pattern)?)
    }

    pub(super) fn compile_localized(pattern: &str, symbols: &Symbols) -> Result<Self, Error> {
        // Translate unquoted syntax once. Literal ASCII punctuation must
        // remain literal if the corresponding local symbol is different.
        let local = symbols.characters();
        let standard = ['0', ',', '.', '‰', '%', '#', ';', '-'];
        let input = tokens(pattern)?;
        let mut result = Vec::with_capacity(input.len());
        let mut rest = input.as_slice();
        let mut digits = false;
        let exponent_len = symbols.exponent.chars().count();
        while let Some((&(ch, quoted), tail)) = rest.split_first() {
            let token = if quoted || ch == '¤' {
                (ch, quoted)
            } else if let Some(index) = local[..standard.len()]
                .iter()
                .position(|&c| u32::from(c) == ch as u32)
            {
                (standard[index], false)
            } else if digits
                && exponent_len != 0
                && exponent_len <= rest.len()
                && symbols
                    .exponent
                    .chars()
                    .zip(rest)
                    .all(|(c, t)| *t == (c, false))
            {
                rest = &rest[exponent_len..];
                result.push(('E', false));
                continue;
            } else {
                (ch, true)
            };
            digits = matches!(token, ('0' | '#' | '.' | ',', false));
            result.push(token);
            rest = tail;
        }
        Self::compile_tokens(result)
    }

    fn compile_tokens(mut pattern: Vec<(char, bool)>) -> Result<Self, Error> {
        let negative = pattern
            .iter()
            .position(|&(ch, quoted)| !quoted && ch == ';')
            .map(|index| {
                let suffix = pattern.split_off(index + 1);
                pattern.pop();
                suffix
            });
        let (positive, digits) = subpattern(&pattern)?;
        let negative = negative
            .map(|pattern| subpattern(&pattern))
            .transpose()?
            .map(|(affix, _)| affix);
        let malformed = || {
            Error::invalid(format!(
                "Malformed pattern \"{pattern_text}\"",
                pattern_text = token_text(&pattern)
            ))
        };
        let (base, exponent) = digits.split_once('E').unwrap_or((&digits, ""));
        if digits.contains('E') && (exponent.is_empty() || !exponent.chars().all(|ch| ch == '0')) {
            return Err(malformed());
        }
        let (integer, fraction) = base.split_once('.').unwrap_or((base, ""));
        if !integer.chars().all(|ch| matches!(ch, ',' | '#' | '0'))
            || !fraction.chars().all(|ch| matches!(ch, '0' | '#'))
            || integer.contains("0#")
            || fraction.contains("#0")
        {
            return Err(malformed());
        }
        let integer_digits = integer.chars().filter(|&ch| ch != ',').count();
        let grouping = integer.rsplit_once(',').map_or(0, |(_, tail)| tail.len());
        let min_integer = integer.chars().filter(|&ch| ch == '0').count();
        let min_fraction = fraction.chars().filter(|&ch| ch == '0').count();
        let affixes = positive.before.iter().chain(&positive.after);
        let monetary = affixes
            .clone()
            .any(|part| matches!(part, AffixPart::Currency(_)));
        let mut multipliers = affixes.filter_map(|part| match part {
            AffixPart::Percent => Some(100),
            AffixPart::Permille => Some(1000),
            _ => None,
        });
        let multiplier = multipliers.next().unwrap_or(1);
        if multipliers.next().is_some() {
            return Err(malformed());
        }
        Ok(Self {
            compact: None,
            positive,
            negative,
            min_integer,
            rounding: Rounding::HalfEven,
            max_integer: if exponent.is_empty() {
                i32::MAX as usize
            } else {
                integer_digits
            },
            grouping_used: grouping != 0,
            integer_digits,
            min_fraction,
            max_fraction: fraction.len(),
            grouping,
            exponent_digits: exponent.len(),
            decimal_always: base.ends_with('.'),
            monetary,
            multiplier,
            strict: false,
        })
    }

    pub(super) fn pattern(&self) -> String {
        fn affix(out: &mut String, parts: &[AffixPart]) {
            for part in parts {
                match *part {
                    AffixPart::Text('\'') => out.push_str("''"),
                    AffixPart::Text(ch) if "#0,.;%‰¤-".contains(ch) => {
                        out.extend(['\'', ch, '\''])
                    }
                    AffixPart::Text(ch) => out.push(ch),
                    AffixPart::Currency(true) => out.push_str("¤¤"),
                    AffixPart::Currency(false) => out.push('¤'),
                    AffixPart::Percent => out.push('%'),
                    AffixPart::Permille => out.push('‰'),
                    AffixPart::Minus => out.push('-'),
                }
            }
        }
        let mut out = String::new();
        let digits = if self.exponent_digits != 0 {
            self.max_integer
        } else {
            self.grouping.max(self.min_integer) + 1
        };
        for part in std::iter::once(&self.positive).chain(&self.negative) {
            if !out.is_empty() {
                out.push(';');
            }
            affix(&mut out, &part.before);
            for i in (1..=digits).rev() {
                if i < digits && self.grouping_used && self.grouping != 0 && i % self.grouping == 0
                {
                    out.push(',');
                }
                out.push(if i <= self.min_integer { '0' } else { '#' });
            }
            if self.max_fraction != 0 || self.decimal_always {
                out.push('.');
            }
            out.extend(std::iter::repeat_n('0', self.min_fraction));
            out.extend(std::iter::repeat_n(
                '#',
                self.max_fraction - self.min_fraction,
            ));
            if self.exponent_digits != 0 {
                out.push('E');
                out.extend(std::iter::repeat_n('0', self.exponent_digits));
            }
            affix(&mut out, &part.after);
        }
        out
    }

    pub(super) fn message_pattern(&self, symbols: Option<&Symbols>, integer: bool) -> String {
        if let Some(compact) = &self.compact {
            if let Some(symbols) = symbols {
                for long in [false, true] {
                    if Self::compact_template(symbols, long)
                        .and_then(|d| d.compact.as_ref())
                        .is_some_and(|v| std::sync::Arc::ptr_eq(v, compact))
                    {
                        return if long {
                            ",number,compact_long"
                        } else {
                            ",number,compact_short"
                        }
                        .into();
                    }
                }
            }
            return String::new();
        }
        let pattern = self.pattern();
        if let Some(symbols) = symbols {
            for style in [
                Style::Number,
                Style::Integer,
                Style::Currency,
                Style::Percent,
            ] {
                if integer == matches!(style, Style::Integer)
                    && symbols.decimal(&style).pattern() == pattern
                {
                    return style
                        .keyword()
                        .map(|k| format!(",number,{k}"))
                        .unwrap_or_else(|| ",number".into());
                }
            }
        }
        format!(",number,{pattern}")
    }

    pub(super) fn setting(&self, key: i32) -> Option<i32> {
        use unjw::wasm::archive_runtime::decimal_format as abi;
        Some(match key {
            abi::MULTIPLIER => self.multiplier,
            abi::STRICT => i32::from(self.strict),
            abi::ROUNDING => self.rounding as i32,
            abi::MIN_INTEGER => self.min_integer as i32,
            abi::MAX_INTEGER => self.max_integer as i32,
            abi::MIN_FRACTION => self.min_fraction as i32,
            abi::MAX_FRACTION => self.max_fraction as i32,
            abi::GROUPING_SIZE => self.grouping as i32,
            abi::GROUPING_USED => i32::from(self.grouping_used),
            abi::ALWAYS_DECIMAL => i32::from(self.decimal_always),
            _ => return None,
        })
    }

    pub(super) fn configure(&mut self, key: i32, value: i32) {
        use unjw::wasm::archive_runtime::decimal_format as abi;
        let digits = value.max(0) as usize;
        match key {
            abi::MULTIPLIER => self.multiplier = value,
            abi::STRICT => self.strict = value != 0,
            abi::ROUNDING => {
                if let Some(mode) = Rounding::VALUES.get(value as usize) {
                    self.rounding = *mode;
                }
            }
            abi::MIN_INTEGER => {
                self.min_integer = digits;
                self.max_integer = self.max_integer.max(digits);
            }
            abi::MAX_INTEGER => {
                self.max_integer = digits;
                self.min_integer = self.min_integer.min(digits);
            }
            abi::MIN_FRACTION => {
                self.min_fraction = digits;
                self.max_fraction = self.max_fraction.max(digits);
            }
            abi::MAX_FRACTION => {
                self.max_fraction = digits;
                self.min_fraction = self.min_fraction.min(digits);
            }
            abi::GROUPING_SIZE => self.grouping = digits,
            abi::GROUPING_USED => self.grouping_used = value != 0,
            abi::ALWAYS_DECIMAL => self.decimal_always = value != 0,
            _ => unreachable!("validated decimal setting"),
        }
    }

    fn prefix(
        &self,
        symbols: &Symbols,
        negative: bool,
        pos: &mut Position,
    ) -> (String, &[AffixPart]) {
        let affix = if negative {
            self.negative.as_ref()
        } else {
            None
        };
        let mut result = String::new();
        if negative && affix.is_none() {
            result.push_str(&symbols.minus);
            pos.record(Field::Sign, 0, result.len());
        }
        let affix = affix.unwrap_or(&self.positive);
        render_affix(&affix.before, symbols, &mut result, pos);
        (result, &affix.after)
    }

    pub(super) fn affixes(&self, symbols: &Symbols, negative: bool) -> (String, String) {
        let mut pos = Position::new(-1);
        let (prefix, parts) = self.prefix(symbols, negative, &mut pos);
        let mut suffix = String::new();
        render_affix(parts, symbols, &mut suffix, &mut pos);
        (prefix, suffix)
    }

    pub(super) fn update_affix(&mut self, key: i32, value: &str) {
        // The implicit negative prefix must retain its original value if the
        // positive prefix changes independently after pattern compilation.
        if self.negative.is_none() {
            let mut negative = self.positive.clone();
            negative.before.insert(0, AffixPart::Minus);
            self.negative = Some(negative);
        }
        let target = if key < 2 {
            &mut self.positive
        } else {
            self.negative.as_mut().unwrap()
        };
        let parts = if key % 2 == 0 {
            &mut target.before
        } else {
            &mut target.after
        };
        *parts = value.chars().map(AffixPart::Text).collect();
    }

    pub(super) fn localized_pattern(&self, symbols: &Symbols) -> String {
        let local = symbols.characters();
        let standard = ['0', ',', '.', '‰', '%', '#', ';', '-'];
        let mut out = String::new();
        let mut quoted = false;
        for ch in self.pattern().chars() {
            if ch == '\'' {
                quoted = !quoted;
            }
            if !quoted && ch == 'E' {
                out.push_str(&symbols.exponent);
            } else if !quoted && let Some(i) = standard.iter().position(|&c| c == ch) {
                out.push(char::from_u32(u32::from(local[i])).unwrap_or(ch));
            } else {
                out.push(ch);
            }
        }
        out
    }

    pub(super) fn description_pattern(&self) -> String {
        if let Some(compact) = &self.compact {
            compact.description.clone()
        } else {
            self.pattern()
        }
    }

    pub(super) fn equivalent(&self, other: &Self) -> bool {
        use unjw::wasm::archive_runtime::decimal_format as abi;
        (abi::MIN_FRACTION..=abi::STRICT).all(|key| self.setting(key) == other.setting(key))
            && self.positive == other.positive
            && self.negative == other.negative
            && self.monetary == other.monetary
            && self.exponent_digits == other.exponent_digits
            && self.compact.as_ref().map(|c| (&c.rules, &c.description))
                == other.compact.as_ref().map(|c| (&c.rules, &c.description))
    }

    fn separator(&self, symbols: &Symbols) -> char {
        if self.monetary {
            symbols.monetary_decimal
        } else {
            symbols.decimal
        }
    }

    pub(super) fn format(&self, symbols: &Symbols, value: Number) -> String {
        self.format_checked(symbols, value)
            .expect("default pattern supports rounding")
    }

    pub(super) fn format_checked(&self, symbols: &Symbols, value: Number) -> Option<String> {
        self.format_positioned(symbols, value, &mut Position::new(-1))
    }

    pub(super) fn format_positioned(
        &self,
        symbols: &Symbols,
        value: Number,
        pos: &mut Position,
    ) -> Option<String> {
        if let Some(compact) = &self.compact {
            match value {
                Number::Int(n) => {
                    return compact.format(self, symbols, &n.to_string(), 0, false, pos);
                }
                Number::Float(n) if n.is_finite() => {
                    let text = n.abs().to_string();
                    let scale = text.split_once('.').map_or(0, |(_, f)| f.len() as i32);
                    let digits = text.replace('.', "");
                    let trimmed = digits.trim_start_matches('0');
                    let mut coefficient = if trimmed.is_empty() {
                        "0".to_string()
                    } else {
                        trimmed.to_owned()
                    };
                    if n.is_sign_negative() {
                        coefficient.insert(0, '-');
                    }
                    return compact.format(self, symbols, &coefficient, scale, false, pos);
                }
                _ => {}
            }
        }
        let negative = match value {
            Number::Int(value) => value < 0,
            Number::Float(value) if value.is_nan() => {
                pos.record(Field::Integer, 0, symbols.nan.len());
                return Some(symbols.nan.to_string());
            }
            Number::Float(value) => value.is_sign_negative(),
        };
        if self.multiplier == 0 && !value.as_float().is_finite() {
            pos.record(Field::Integer, 0, symbols.nan.len());
            return Some(symbols.nan.to_string());
        }
        let negative = (negative ^ (self.multiplier < 0))
            && (self.multiplier != 0 || matches!(value, Number::Float(_)));
        let (mut result, suffix) = self.prefix(symbols, negative, pos);
        let mut exponent = None;
        let ascii = match value {
            Number::Int(value) if self.exponent_digits == 0 => (u128::from(value.unsigned_abs())
                * u128::from(self.multiplier.unsigned_abs()))
            .to_string(),
            _ => {
                let value = value.as_float().abs() * f64::from(self.multiplier.unsigned_abs());
                if !value.is_finite() {
                    let start = result.len();
                    result.push_str(&symbols.infinity);
                    pos.record(Field::Integer, start, result.len());
                    render_affix(suffix, symbols, &mut result, pos);
                    return Some(result);
                }
                if self.exponent_digits != 0 {
                    let (mantissa, power) = self.scientific(value, negative)?;
                    exponent = Some(power);
                    mantissa
                } else if value >= 1.0e16 {
                    value.to_string()
                } else {
                    super::super::big_decimal::rounded_magnitude(
                        value,
                        negative,
                        self.max_fraction.min(340),
                        self.rounding,
                    )?
                }
            }
        };
        Some(self.finish(
            symbols,
            (result, suffix),
            &ascii,
            exponent.map(i64::from),
            false,
            pos,
        ))
    }

    // Work in decimal positions. The coefficient has no point and no leading
    // zeros. Percent and per-mille move the point without multiplying a bignum.
    pub(super) fn format_exact(
        &self,
        symbols: &Symbols,
        coefficient: &str,
        scale: i32,
        pos: &mut Position,
    ) -> Option<String> {
        let factor = self.multiplier.unsigned_abs();
        let negative = (coefficient.starts_with('-') ^ (self.multiplier < 0))
            && factor != 0
            && coefficient != "0";
        let digits = coefficient.trim_start_matches('-');
        let scaled;
        let (digits, shift) = match factor {
            1 => (digits, 0),
            10 => (digits, 1),
            100 => (digits, 2),
            1000 => (digits, 3),
            0 => ("0", 0),
            _ => {
                let mut carry = 0u64;
                let mut bytes = Vec::with_capacity(digits.len() + 10);
                for digit in digits.bytes().rev() {
                    carry += u64::from(digit - b'0') * u64::from(factor);
                    bytes.push(b'0' + (carry % 10) as u8);
                    carry /= 10;
                }
                while carry != 0 {
                    bytes.push(b'0' + (carry % 10) as u8);
                    carry /= 10;
                }
                bytes.reverse();
                scaled = String::from_utf8(bytes).ok()?;
                (scaled.as_str(), 0)
            }
        };
        let mut point = digits.len() as i64 - i64::from(scale) + shift;
        let scientific = self.exponent_digits != 0;
        let keep = if scientific {
            (self.integer_digits + self.max_fraction) as i64
        } else {
            point + self.max_fraction as i64
        };
        let mut magnitude = digits.to_owned();
        // DecimalFormat discards a magnitude entirely below the first
        // rounding digit, even with UP or UNNECESSARY.
        if keep < 0 {
            magnitude.clear();
        } else if keep < digits.len() as i64 && digits != "0" {
            let drop = (digits.len() as i64 - keep) as usize;
            let (retained, increment) = super::super::big_decimal::round_digits(
                digits.as_bytes(),
                drop,
                self.rounding,
                negative,
            )
            .ok()?;
            magnitude.truncate(retained);
            if increment {
                let last = magnitude.trim_end_matches('9').len();
                if last == 0 {
                    magnitude = "1".into();
                    point += 1;
                } else {
                    let digit = magnitude.as_bytes()[last - 1] + 1;
                    magnitude.truncate(last - 1);
                    magnitude.push(char::from(digit));
                }
            }
        }
        let zero = magnitude.is_empty() || magnitude == "0";
        if zero {
            magnitude = "0".into();
            point = 1;
        }
        let exponent = if scientific {
            let width = self.integer_digits.max(1) as i64;
            let minimum = self.min_integer.max(1) as i64;
            let power = if zero {
                0
            } else if width > minimum {
                (point - 1).div_euclid(width) * width
            } else {
                point - minimum
            };
            point -= power;
            Some(power)
        } else {
            None
        };
        let mut ascii = String::new();
        if point <= 0 {
            ascii.push_str("0.");
            ascii.extend(std::iter::repeat_n('0', (-point) as usize));
            ascii.push_str(&magnitude);
        } else {
            let end = point as usize;
            let start = end.saturating_sub(self.max_integer);
            let split = end.min(magnitude.len());
            ascii.push_str(&magnitude[start.min(split)..split]);
            ascii.extend(std::iter::repeat_n('0', end - split.max(start)));
            if split < magnitude.len() {
                ascii.push('.');
                ascii.push_str(&magnitude[split..]);
            }
        }
        Some(self.finish(
            symbols,
            self.prefix(symbols, negative, pos),
            &ascii,
            exponent,
            true,
            pos,
        ))
    }

    fn finish(
        &self,
        symbols: &Symbols,
        affixes: (String, &[AffixPart]),
        ascii: &str,
        exponent: Option<i64>,
        exact: bool,
        pos: &mut Position,
    ) -> String {
        let (mut result, suffix) = affixes;
        let (integer, fraction) = ascii.split_once('.').unwrap_or((ascii, ""));
        let fraction = fraction.trim_end_matches('0');
        let min_fraction = if exact {
            self.min_fraction
        } else {
            self.min_fraction.min(340)
        };
        let min_integer = if exact {
            self.min_integer
        } else {
            self.min_integer.min(309)
        };
        let integer = &integer[integer.len().saturating_sub(self.max_integer)..];
        let integer =
            if integer == "0" && min_integer == 0 && (!fraction.is_empty() || min_fraction != 0) {
                ""
            } else {
                integer
            };
        let leading = min_integer.saturating_sub(integer.len());
        let digits = leading + integer.len();
        let start = result.len();
        for (index, byte) in std::iter::repeat_n(b'0', leading)
            .chain(integer.bytes())
            .enumerate()
        {
            if index != 0
                && self.grouping_used
                && self.grouping != 0
                && (digits - index).is_multiple_of(self.grouping)
            {
                let group = result.len();
                result.push(symbols.grouping);
                pos.record(Field::GroupingSeparator, group, result.len());
            }
            pos.push_digit(&mut result, symbols.zero, byte);
        }
        pos.record(Field::Integer, start, result.len());
        if min_fraction != 0 || !fraction.is_empty() || self.decimal_always {
            let separator = result.len();
            result.push(self.separator(symbols));
            pos.record(Field::DecimalSeparator, separator, result.len());
            let start = result.len();
            for byte in fraction.bytes().chain(std::iter::repeat_n(
                b'0',
                min_fraction.saturating_sub(fraction.len()),
            )) {
                pos.push_digit(&mut result, symbols.zero, byte);
            }
            pos.record(Field::Fraction, start, result.len());
        } else {
            pos.record(Field::Fraction, result.len(), result.len());
        }
        if let Some(exponent) = exponent {
            let symbol = result.len();
            result.push_str(&symbols.exponent);
            pos.record(Field::ExponentSymbol, symbol, result.len());
            if exponent < 0 {
                let sign = result.len();
                result.push_str(&symbols.minus);
                pos.record(Field::ExponentSign, sign, result.len());
            }
            let start = result.len();
            let power = exponent.unsigned_abs().to_string();
            for byte in std::iter::repeat_n(b'0', self.exponent_digits.saturating_sub(power.len()))
                .chain(power.bytes())
            {
                pos.push_digit(&mut result, symbols.zero, byte);
            }
            pos.record(Field::Exponent, start, result.len());
        }
        render_affix(suffix, symbols, &mut result, pos);
        result
    }

    fn scientific(&self, value: f64, negative: bool) -> Option<(String, i32)> {
        let min_integer = self.min_integer.clamp(1, 309);
        let engineering = self.integer_digits > min_integer;
        let interval = if engineering {
            self.integer_digits as i32
        } else {
            1
        };
        let scientific = format!("{value:e}");
        let (leading, power) = scientific.split_once('e').expect("scientific notation");
        let power = power.parse::<i32>().expect("scientific power");
        let mut exponent = if value == 0.0 {
            0
        } else if engineering {
            power.div_euclid(interval) * interval
        } else {
            power - min_integer as i32 + 1
        };
        // A wide pattern can shift a finite double past f64::MAX. At this
        // width all significant digits already fit in the integer part.
        let shift = power - exponent;
        if shift >= f64::MAX_10_EXP {
            let mut digits = leading.replace('.', "");
            let width = shift as usize + 1;
            digits.extend(std::iter::repeat_n('0', width.saturating_sub(digits.len())));
            return Some((digits, exponent));
        }
        let mut leading =
            leading.parse::<f64>().expect("scientific mantissa") * 10.0f64.powi(shift);
        let significant = self.integer_digits + self.max_fraction;
        let fraction_digits = |value: f64| {
            let integer = if value >= 1.0 {
                (value.log10().floor() as usize) + 1
            } else {
                1
            };
            significant.saturating_sub(integer).min(340)
        };
        let round = |leading| {
            super::super::big_decimal::rounded_magnitude(
                leading,
                negative,
                fraction_digits(leading),
                self.rounding,
            )
        };
        let mut mantissa = round(leading)?;
        let cutoff = 10.0f64.powi(if engineering {
            interval
        } else {
            min_integer as i32
        });
        if mantissa
            .parse::<f64>()
            .is_ok_and(|rounded| rounded >= cutoff)
        {
            leading /= 10.0f64.powi(interval);
            exponent += interval;
            mantissa = round(leading)?;
        }
        Some((mantissa, exponent))
    }

    pub(super) fn parse(
        &self,
        symbols: &Symbols,
        source: &[u16],
        integer_only: bool,
        exact: bool,
    ) -> Option<(Parsed, usize)> {
        let result = if let Some(compact) = &self.compact {
            compact.parse(self, symbols, source, integer_only, exact)
        } else {
            self.parse_number(symbols, source, integer_only, exact)
        };
        result.filter(|(_, n)| !self.strict || *n == source.len())
    }

    fn parse_number(
        &self,
        symbols: &Symbols,
        source: &[u16],
        integer_only: bool,
        exact: bool,
    ) -> Option<(Parsed, usize)> {
        let nan: Vec<_> = symbols.nan.encode_utf16().collect();
        if source.starts_with(&nan) && !nan.is_empty() {
            return Some((Parsed::Primitive(Number::Float(f64::NAN)), nan.len()));
        }
        [false, true]
            .into_iter()
            .filter_map(|negative| {
                let (before, after) = self.affixes(symbols, negative);
                let prefix: Vec<_> = before.encode_utf16().collect();
                let suffix: Vec<_> = after.encode_utf16().collect();
                let text = source.strip_prefix(prefix.as_slice())?;
                let infinity: Vec<_> = symbols.infinity.encode_utf16().collect();
                if let Some(rest) = text
                    .strip_prefix(infinity.as_slice())
                    .filter(|rest| rest.starts_with(&suffix))
                {
                    return Some((
                        Parsed::Primitive(Number::Float(if negative {
                            f64::NEG_INFINITY
                        } else {
                            f64::INFINITY
                        })),
                        source.len() - rest.len() + suffix.len(),
                    ));
                }
                let mut ascii = String::new();
                let mut point = false;
                let mut digits = 0;
                let mut length = 0;
                let mut last_separator: Option<usize> = None;
                let sep = self.separator(symbols) as u16;
                for &unit in text {
                    if let Some(value) = decimal_digit(symbols, unit) {
                        ascii.push(char::from(b'0' + value as u8));
                        digits += 1;
                    } else if !point && unit == sep && !integer_only {
                        if self.strict
                            && last_separator.is_some_and(|n| digits - n != self.grouping)
                        {
                            return None;
                        }
                        ascii.push('.');
                        point = true;
                    } else if !point && unit == symbols.grouping as u16 && self.grouping_used {
                        if self.strict
                            && (digits == 0
                                || digits > self.grouping && last_separator.is_none()
                                || last_separator.is_some_and(|n| digits - n != self.grouping))
                        {
                            return None;
                        }
                        last_separator = Some(digits);
                        if text
                            .get(length + 1)
                            .and_then(|&next| decimal_digit(symbols, next))
                            .is_none()
                        {
                            break;
                        }
                    } else {
                        break;
                    }
                    length += 1;
                }
                if self.strict
                    && !point
                    && last_separator.is_some_and(|n| digits - n != self.grouping)
                {
                    return None;
                }
                if digits != 0 && self.compact.is_none() {
                    length += parse_exponent(symbols, &text[length..], &mut ascii);
                }
                if digits == 0 || !text[length..].starts_with(&suffix) {
                    return None;
                }
                let consumed = prefix.len() + length + suffix.len();
                let negative = negative ^ (self.multiplier < 0);
                if negative {
                    ascii.insert(0, '-');
                }
                let divisor = self.multiplier.unsigned_abs();
                if divisor == 0 {
                    return Some((
                        Parsed::Primitive(Number::Float(ascii.parse::<f64>().ok()? / 0.0)),
                        consumed,
                    ));
                }
                if exact {
                    return Some((Parsed::Exact(ascii, divisor), consumed));
                }
                if !point
                    && let Ok(integer) = ascii.parse::<i64>()
                    && integer % i64::from(divisor) == 0
                    && (integer_only || !negative || integer != 0)
                {
                    return Some((
                        Parsed::Primitive(Number::Int(integer / i64::from(divisor))),
                        consumed,
                    ));
                }
                let float = ascii.parse::<f64>().ok()? / f64::from(divisor);
                let integral = float as i64;
                let exact = !float.is_sign_negative() || float != 0.0;
                let value = if exact && float == integral as f64 && float < i64::MAX as f64 {
                    Number::Int(integral)
                } else {
                    Number::Float(float)
                };
                Some((Parsed::Primitive(value), consumed))
            })
            .max_by_key(|(_, length)| *length)
    }
}

fn parse_exponent(symbols: &Symbols, tail: &[u16], ascii: &mut String) -> usize {
    let exponent: Vec<_> = symbols.exponent.encode_utf16().collect();
    let Some(after) = tail.strip_prefix(exponent.as_slice()) else {
        return 0;
    };
    let minus: Vec<_> = symbols.minus.encode_utf16().collect();
    let sign = if !minus.is_empty() && after.starts_with(&minus) {
        minus.len()
    } else {
        0
    };
    let digits: Vec<_> = after[sign..]
        .iter()
        .map_while(|&unit| decimal_digit(symbols, unit))
        .collect();
    if digits.is_empty() {
        return 0;
    }
    ascii.push('e');
    if sign != 0 {
        ascii.push('-');
    }
    ascii.extend(digits.iter().map(|&value| char::from(b'0' + value as u8)));
    exponent.len() + sign + digits.len()
}

fn tokens(pattern: &str) -> Result<Vec<(char, bool)>, Error> {
    let mut chars = pattern.chars().peekable();
    let mut result = Vec::new();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        if ch == '\'' {
            if chars.next_if_eq(&'\'').is_some() {
                result.push(('\'', true));
            } else {
                quoted = !quoted;
            }
        } else {
            result.push((ch, quoted));
        }
    }
    if quoted {
        return Err(Error::invalid(format!("Malformed pattern \"{pattern}\"")));
    }
    Ok(result)
}

fn token_text(tokens: &[(char, bool)]) -> String {
    tokens.iter().map(|&(ch, _)| ch).collect()
}

fn subpattern(tokens: &[(char, bool)]) -> Result<(Affix, String), Error> {
    let digits = |(ch, quoted): (char, bool)| !quoted && matches!(ch, '0' | '#' | '.' | ',');
    let start = tokens
        .iter()
        .copied()
        .position(digits)
        .unwrap_or(tokens.len());
    let mut end = start;
    while tokens
        .get(end)
        .copied()
        .is_some_and(|token| digits(token) || token == ('E', false))
    {
        end += 1;
    }
    if tokens[end..].iter().copied().any(digits) {
        return Err(Error::invalid(format!(
            "Malformed pattern \"{}\"",
            token_text(tokens)
        )));
    }
    Ok((
        Affix {
            before: affix(&tokens[..start]),
            after: affix(&tokens[end..]),
        },
        token_text(&tokens[start..end]),
    ))
}

fn affix(tokens: &[(char, bool)]) -> Vec<AffixPart> {
    let mut tokens = tokens.iter().copied().peekable();
    let mut result = Vec::new();
    while let Some((ch, quoted)) = tokens.next() {
        result.push(match (ch, quoted) {
            ('¤', false) => AffixPart::Currency(tokens.next_if_eq(&('¤', false)).is_some()),
            ('%', false) => AffixPart::Percent,
            ('‰', false) => AffixPart::Permille,
            ('-', false) => AffixPart::Minus,
            _ => AffixPart::Text(ch),
        });
    }
    result
}

fn render_affix(parts: &[AffixPart], symbols: &Symbols, result: &mut String, pos: &mut Position) {
    for part in parts {
        let begin = result.len();
        match *part {
            AffixPart::Text(ch) => result.push(ch),
            AffixPart::Currency(true) => result.push_str(&symbols.currency_code),
            AffixPart::Currency(false) => result.push_str(&symbols.currency),
            AffixPart::Percent => result.push(symbols.percent),
            AffixPart::Permille => result.push(symbols.permille),
            AffixPart::Minus => result.push_str(if symbols.minus.is_empty() {
                "-"
            } else {
                symbols.minus.as_ref()
            }),
        }
        let field = match part {
            AffixPart::Text(_) => continue,
            AffixPart::Currency(_) => Field::Currency,
            AffixPart::Percent => Field::Percent,
            AffixPart::Permille => Field::Permille,
            AffixPart::Minus => Field::Sign,
        };
        pos.record(field, begin, result.len());
    }
}

fn decimal_digit(symbols: &Symbols, unit: u16) -> Option<u32> {
    match unit.checked_sub(symbols.zero) {
        Some(value @ 0..=9) => Some(u32::from(value)),
        _ => super::super::big_integer::digit(unit, 10),
    }
}
