//! OpenJDK compact patterns by release and locale. Share pattern sets between
//! aliases, and parse only the sets selected by a Java application.
use super::*;
use std::sync::Arc;
mod custom;

type Index = HashMap<(i32, bool), HashMap<&'static str, usize>>;
struct Row {
    data: &'static str,
    template: OnceLock<Box<Decimal>>,
}
static DATA: LazyLock<(Index, Vec<Row>)> = LazyLock::new(|| {
    static TEXT: OnceLock<String> = OnceLock::new();
    let text = TEXT.get_or_init(|| {
        crate::runtime_cli::archive::release_data::read_runtime_table("compact-formats.tsv")
    });
    let mut index = Index::new();
    let mut rows = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(4, '\t');
        let release = parts.next().unwrap().parse().unwrap();
        let long = parts.next() == Some("LONG");
        let tags = parts.next().unwrap();
        for tag in tags.split(',') {
            index
                .entry((release, long))
                .or_default()
                .insert(tag, rows.len());
        }
        rows.push(Row {
            data: parts.next().unwrap(),
            template: OnceLock::new(),
        });
    }
    (index, rows)
});

pub(super) struct Compact {
    pub(super) description: String,
    release: i32,
    pub(super) rules: Cow<'static, str>,
    fallback: Option<Decimal>,
    patterns: Vec<Vec<Pattern>>,
}

struct Pattern {
    category: Cow<'static, str>,
    negative: Option<Affix>,
    prefix: String,
    suffix: String,
    power: i32,
    digits: bool,
}

fn patterns(index: usize, text: &'static str) -> Vec<Pattern> {
    let text = text.trim_start_matches('{').trim_end_matches('}');
    let mut result = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // Category boundaries are spaces followed by a plural keyword.
        // Quoted spaces, including those in the middle of a suffix, are literal.
        let end = rest
            .match_indices(' ')
            .find(|(i, _)| {
                rest[i + 1..]
                    .split_once(':')
                    .is_some_and(|(word, _)| word.chars().all(|c| c.is_ascii_alphanumeric()))
            })
            .map_or(rest.len(), |(i, _)| i);
        let token = &rest[..end];
        rest = rest[end..].trim_start_matches(' ');
        let (category, raw) = token.split_once(':').unwrap_or(("other", token));
        if !matches!(category, "one" | "two" | "zero" | "few" | "many" | "other") {
            continue;
        }
        if raw.contains(';') {
            result.push(
                custom::parse(index, token, category, raw).expect("valid JDK compact affixes"),
            );
            continue;
        }
        let raw = raw.replace("''", "\0").replace('\'', "").replace('\0', "'");
        let first = raw.find('0').unwrap_or(raw.len());
        let width = raw[first..].bytes().take_while(|&b| b == b'0').count();
        let prefix = raw[..first].to_owned();
        let suffix = raw[first + width..].to_owned();
        let power = if prefix.is_empty() && suffix.is_empty() {
            0
        } else {
            (index + 1).saturating_sub(width.max(1)) as i32
        };
        result.push(Pattern {
            category: Cow::Borrowed(category),
            negative: None,
            prefix,
            suffix,
            power,
            digits: width != 0,
        });
    }
    result
}

impl Decimal {
    fn compact_row(symbols: &Symbols, long: bool) -> Option<&'static Row> {
        let (release, locale) = symbols.locale;
        let table = DATA.0.get(&(release, long))?;
        let index = table
            .get(locale)
            .or_else(|| table.get(locale.split('-').next()?))
            .or_else(|| table.get("und"))?;
        Some(&DATA.1[*index])
    }

    pub(in crate::runtime_cli::archive::message_format) fn distinct_long(
        symbols: &Symbols,
    ) -> bool {
        Self::compact_row(symbols, true).map(|row| row.data)
            != Self::compact_row(symbols, false).map(|row| row.data)
    }

    pub(in crate::runtime_cli::archive::message_format) fn format_coefficient(
        &self,
        symbols: &Symbols,
        coefficient: &str,
        scale: i32,
        decimal: bool,
        pos: &mut Position,
    ) -> Option<String> {
        let Some(compact) = &self.compact else {
            return self.format_exact(symbols, coefficient, scale, pos);
        };
        compact.format(
            self,
            symbols,
            coefficient,
            scale,
            decimal || coefficient.parse::<i64>().is_err(),
            pos,
        )
    }

    // MessageFormat reads the shared template. Standalone mutable formatters
    // start with an independent copy of its settings.
    pub(in crate::runtime_cli::archive::message_format) fn compact_template(
        symbols: &Symbols,
        long: bool,
    ) -> Option<&'static Self> {
        let row = Self::compact_row(symbols, long)?;
        let release = symbols.locale.0;
        Some(row.template.get_or_init(|| {
            let mut fields = row.data.split('\t');
            let compact = Compact {
                description: format!(
                    "{}\", compact patterns: \"[{}]",
                    symbols.number_pattern(1).unwrap_or("#,##0.###"),
                    row.data.split('\t').skip(1).collect::<Vec<_>>().join(", ")
                ),
                release,
                fallback: None,
                rules: Cow::Borrowed(fields.next().unwrap()),
                patterns: fields.enumerate().map(|(i, s)| patterns(i, s)).collect(),
            };
            let mut decimal = Decimal::compile("0").expect("valid compact base");
            decimal.max_integer = 309;
            decimal.compact = Some(Arc::new(compact));
            Box::new(decimal)
        }))
    }
}

// The JDK data uses CLDR's disjunctions of conjunctions, with integer
// ranges and optional modulus. CompactNumberFormat uses the same numeric
// operand for i and n and zero for the remaining operands.
fn plural(rules: &str, n: f64) -> &str {
    let matches = |relation: &str| -> Option<bool> {
        let (left, right) = relation
            .split_once(" = ")
            .or_else(|| relation.split_once(" != "))?;
        let (key, modulus) = left
            .split_once(" % ")
            .map_or((left, None), |(k, m)| (k, Some(m)));
        let mut x = match key.split(" / ").next()? {
            "i" | "n" => n,
            "v" | "w" | "f" | "t" | "e" => 0.0,
            _ => return None,
        };
        if let Some((_, m)) = left.split_once(" / ") {
            x /= m.parse::<f64>().ok()?;
        }
        if let Some(m) = modulus {
            x %= m.parse::<f64>().ok()?;
        }
        let hit = right.split(',').any(|range| {
            let (a, b) = range.split_once("..").unwrap_or((range, range));
            a.parse::<f64>().is_ok_and(|v| x >= v) && b.parse::<f64>().is_ok_and(|v| x <= v)
        });
        Some(hit != relation.contains(" != "))
    };
    for rule in rules.split(';') {
        if let Some((name, expr)) = rule.split_once(':')
            && expr.split(" or ").any(|clause| {
                clause
                    .split(" and ")
                    .all(|term| matches(term) == Some(true))
            })
        {
            return name;
        }
    }
    "other"
}

// Round before choosing the magnitude. The same coefficient is used for
// display so short custom divisors cannot expose discarded fractional digits.
fn round_digits(digits: &str, drop: usize, mode: Rounding, negative: bool) -> Option<String> {
    let (keep, increment) =
        super::super::super::big_decimal::round_digits(digits.as_bytes(), drop, mode, negative)
            .ok()?;
    let mut rounded = digits.as_bytes()[..keep].to_vec();
    if increment {
        let mut carry = true;
        for digit in rounded.iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                carry = false;
                break;
            }
            *digit = b'0';
        }
        if carry {
            rounded.insert(0, b'1');
        }
    }
    if rounded.is_empty() {
        rounded.push(b'0');
    }
    String::from_utf8(rounded).ok()
}

impl Compact {
    fn fallback(symbols: &Symbols) -> Decimal {
        let mut f = symbols.decimal(&Style::Number).clone();
        f.max_fraction = 0;
        f.min_fraction = 0;
        f
    }

    pub(super) fn format(
        &self,
        settings: &Decimal,
        symbols: &Symbols,
        coefficient: &str,
        scale: i32,
        fixed_scale: bool,
        pos: &mut Position,
    ) -> Option<String> {
        let negative = coefficient.starts_with('-');
        let digits = coefficient.trim_start_matches('-');
        // Increment detection uses the original input, even when its
        // rounded magnitude has selected the next pattern already.
        let original = digits.parse::<f64>().ok()? / 10f64.powi(scale);
        let places = settings.min_fraction as i32;
        let rounded;
        let rounded_input = scale > places;
        let (digits, scale) = if rounded_input {
            rounded = round_digits(
                digits,
                (scale - places) as usize,
                settings.rounding,
                negative && !fixed_scale,
            )?;
            (rounded.as_str(), places)
        } else {
            (digits, scale)
        };
        let value = if rounded_input {
            digits.parse::<f64>().ok()? / 10f64.powi(scale)
        } else {
            original
        };
        let order = (digits.len() as i64 - 1 - i64::from(scale)).max(0) as usize;
        let fallback = |pos: &mut Position| {
            let raw = if negative {
                Cow::Owned(format!("-{digits}"))
            } else {
                Cow::Borrowed(digits)
            };
            if let Some(base) = &self.fallback {
                base.format_exact(symbols, &raw, scale, pos)
            } else {
                Self::fallback(symbols).format_exact(symbols, &raw, scale, pos)
            }
        };
        let Some(last) = self.patterns.len().checked_sub(1) else {
            return fallback(pos);
        };
        let index = order.min(last);
        let mut group = self.patterns.get(index)?;
        let power = |group: &[Pattern]| {
            // The first form fixes the divisor even if a later form replaces
            // its affixes or omits the numeric placeholder.
            group.first().map_or(0, |p| p.power)
        };
        let mut divisor = power(group);
        let mut scaled = value / 10f64.powi(divisor);
        // BigDecimal.valueOf(double).divide(divisor, mode) keeps the
        // dividend scale, including negative scales in scientific notation.
        let divide = |number: f64| {
            let factor = if value >= 1e7 && value.is_finite() {
                let repr = format!("{value:e}");
                let (mantissa, exponent) = repr.split_once('e').unwrap();
                let places = mantissa.split_once('.').map_or(1, |(_, f)| f.len() as i32);
                10f64.powi(places - exponent.parse::<i32>().unwrap())
            } else {
                10.0
            };
            (number * factor).round_ties_even() / factor
        };
        if self.release >= 21
            && !group.is_empty()
            && let Some(next) = self.patterns.get(index + 1)
        {
            let next_power = power(next);
            if next_power > divisor
                && divide(original / 10f64.powi(divisor)) == 10f64.powi(next_power - divisor)
            {
                group = next;
                divisor = next_power;
                scaled = value / 10f64.powi(divisor);
            }
        }
        if group.is_empty()
            || (divisor == 0
                && group
                    .iter()
                    .all(|p| p.prefix.is_empty() && p.suffix.is_empty()))
        {
            return fallback(pos);
        }
        let mut decimal = settings.clone();
        decimal.compact = None;
        if negative {
            decimal.rounding = match decimal.rounding {
                Rounding::Floor => Rounding::Ceiling,
                Rounding::Ceiling => Rounding::Floor,
                other => other,
            };
        }
        if fixed_scale {
            decimal.max_fraction = decimal.min_fraction;
        }
        let mut inner = Position::new(pos.selector);
        let display_scale = scale.checked_add(divisor)?;
        // For a double exactly halfway in decimal notation, the binary
        // quotient may lie on either side of the midpoint (e.g. 9.995).
        let discard = display_scale.saturating_sub(decimal.max_fraction as i32);
        let binary_round = !fixed_scale
            && matches!(decimal.rounding, Rounding::HalfEven)
            && scaled.is_finite()
            && discard > 0
            && digits.len().checked_sub(discard as usize).is_some_and(|i| {
                digits.as_bytes()[i] == b'5'
                    && digits.as_bytes()[i + 1..].iter().all(|&d| d == b'0')
            });
        let exact;
        let (display, display_scale) = if binary_round {
            exact = format!("{:.*}", decimal.max_fraction, scaled).replace('.', "");
            let significant = exact.trim_start_matches('0');
            (
                if significant.is_empty() {
                    "0"
                } else {
                    significant
                },
                decimal.max_fraction as i32,
            )
        } else {
            (digits, display_scale)
        };
        let mut number = decimal.format_exact(symbols, display, display_scale, &mut inner)?;
        let category = if group.len() == 1 && group[0].category == "other" {
            "other"
        } else {
            let rounded = divide(scaled);
            let n = if self.release < 21 || (self.release == 21 && settings.max_fraction == 0) {
                rounded.trunc()
            } else if self.release >= 25 {
                let scale = display_scale;
                let places = decimal.max_fraction as i32;
                if scale > places {
                    let coefficient = round_digits(
                        display,
                        (scale - places) as usize,
                        settings.rounding,
                        negative,
                    )?;
                    coefficient.parse::<f64>().ok()? / 10f64.powi(places)
                } else if binary_round {
                    display.parse::<f64>().ok()? / 10f64.powi(display_scale)
                } else {
                    scaled
                }
            } else {
                rounded
            };
            plural(&self.rules, n)
        };
        let Some(pattern) = group
            .iter()
            .rfind(|p| p.category == category)
            .or_else(|| group.iter().rfind(|p| p.category == "other"))
        else {
            return fallback(pos);
        };
        let mut text = String::new();
        let custom_negative = pattern.negative.as_ref().filter(|_| negative);
        if let Some(affix) = custom_negative {
            render_affix(&affix.before, symbols, &mut text, pos);
        } else if negative {
            text.push_str(&symbols.minus);
            pos.record(Field::Sign, 0, text.len());
        }
        if custom_negative.is_none() {
            text.push_str(&pattern.prefix);
        }
        if !text.is_empty() {
            pos.record(Field::Prefix, 0, text.len());
        }
        if !pattern.digits {
            number.clear();
        } else if !inner.surrogates.is_empty() {
            pos.surrogates.extend(
                inner
                    .surrogates
                    .into_iter()
                    .map(|(offset, unit)| (text.len() + offset, unit)),
            );
        }
        if pattern.digits
            && let Some((start, end)) = inner.span
        {
            pos.span = Some((start + text.len(), end + text.len()));
        }
        text.push_str(&number);
        let start = text.len();
        if let Some(affix) = custom_negative {
            render_affix(&affix.after, symbols, &mut text, pos);
        } else {
            text.push_str(&pattern.suffix);
        }
        if text.len() > start {
            pos.record(Field::Suffix, start, text.len());
        }
        Some(text)
    }

    pub(super) fn parse(
        &self,
        settings: &Decimal,
        symbols: &Symbols,
        source: &[u16],
        integer_only: bool,
        exact: bool,
    ) -> Option<(Parsed, usize)> {
        // Most locales use suffixes only. Parse the numeric part once,
        // then look for the longest matching unit at its UTF-16 end.
        let mut best = settings.parse_number(symbols, source, integer_only, exact);
        let numeric_end = best.as_ref().map_or(0, |(_, n)| *n);
        let mut power = 0;
        for pattern in self
            .patterns
            .iter()
            .flatten()
            .filter(|p| p.power > 0 && p.digits)
        {
            if pattern.prefix.is_empty() && pattern.negative.is_none() {
                if numeric_end == 0 {
                    continue;
                }
                let mut end = numeric_end;
                if pattern.suffix.encode_utf16().all(|unit| {
                    end += 1;
                    source.get(end - 1) == Some(&unit)
                }) && let Some((_, len)) = &mut best
                    && end > *len
                {
                    *len = end;
                    power = pattern.power;
                }
            } else {
                let mut plain = settings.clone();
                plain.negative = pattern.negative.clone();
                plain.positive.before = pattern.prefix.chars().map(AffixPart::Text).collect();
                plain.positive.after = pattern.suffix.chars().map(AffixPart::Text).collect();
                if let Some(candidate) = plain.parse_number(symbols, source, integer_only, exact)
                    && best.as_ref().is_none_or(|(_, n)| *n < candidate.1)
                {
                    best = Some(candidate);
                    power = pattern.power;
                }
            }
        }
        let (parsed, len) = best?;
        if power == 0 {
            return Some((parsed, len));
        }
        let value = match parsed {
            Parsed::Exact(mut text, _) => {
                // Multiplication by an integer retains the parsed scale.
                let frac = text.split_once('.').map_or(0, |(_, f)| f.len());
                text.retain(|c| c != '.');
                text.extend(std::iter::repeat_n('0', power as usize));
                if frac > 0 {
                    text.insert(text.len() - frac, '.');
                }
                Parsed::Exact(text, 1)
            }
            Parsed::Primitive(number) => {
                let n = match number {
                    Number::Int(i) => {
                        if let Some(product) = 10_i64
                            .checked_pow(power as u32)
                            .and_then(|m| i.checked_mul(m))
                        {
                            return Some((Parsed::Primitive(Number::Int(product)), len));
                        }
                        i as f64
                    }
                    Number::Float(f) => f,
                } * 10f64.powi(power);
                let integral = n.fract() == 0.0
                    && n < i64::MAX as f64
                    && n >= i64::MIN as f64
                    && (n != 0.0 || !n.is_sign_negative());
                Parsed::Primitive(if integral {
                    Number::Int(n as i64)
                } else {
                    Number::Float(n)
                })
            }
        };
        Some((value, len))
    }
}
