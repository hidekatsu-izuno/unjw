//! Validate localized templates independently of resolving the locale's date/time patterns.

pub fn validate_skeleton(template: &str) -> Result<(), String> {
    let invalid = || format!("Requested template is invalid: {template}");
    let mut previous = None;
    let mut width = 0;
    for letter in template.chars() {
        let category = match letter {
            'C' | 'H' | 'h' => 'j',
            'v' => 'z',
            other => other,
        };
        let rank = "GyQMwEdBjmsz".find(category).ok_or_else(invalid)?;
        if previous.is_some_and(|i| rank < i) {
            return Err(invalid());
        }
        width = if previous == Some(rank) { width + 1 } else { 1 };
        previous = Some(rank);
        let max = match category {
            'y' | 'w' => continue,
            'G' | 'Q' | 'M' | 'E' | 'B' => 5,
            'z' => 4,
            _ => 2,
        };
        if width > max {
            return Err(invalid());
        }
    }
    Ok(())
}

pub fn localized_skeleton(template: &str, locale: &str) -> Result<String, String> {
    validate_skeleton(template)?;
    let unavailable = || {
        format!(
            "Requested template \"{template}\" cannot be resolved in the locale \"{}\"",
            locale.replace('-', "_")
        )
    };
    let split = template
        .find(['B', 'h', 'H', 'j', 'C', 'm', 's', 'z', 'v'])
        .unwrap_or(template.len());
    let (date, time) = template.split_at(split);
    let japanese = locale.starts_with("ja");
    let us = locale.starts_with("en") && !locale.contains("GB") && !locale.contains("AU");
    if template.is_empty() || date.contains("yyyyy") || time.contains("BB") {
        return Err(unavailable());
    }
    if !us && !japanese {
        return generic_pattern(template, locale);
    }
    let preferred = if us { "h" } else { "H" };
    let time = time.replace(['j', 'C'], preferred);
    let time = clock(&time, japanese).ok_or_else(unavailable)?;
    let date = date_pattern(date, japanese).ok_or_else(unavailable)?;
    Ok(if date.is_empty() {
        time
    } else if time.is_empty() {
        date
    } else {
        format!("{date}{}{time}", if us { ", " } else { " " })
    })
}

// The US and Japanese formats use the same minute/second widths. Their
// day periods differ in position, spacing and choice of 12-hour field.
fn clock(skeleton: &str, japanese: bool) -> Option<String> {
    if skeleton.is_empty() || skeleton == "ms" {
        return Some(if skeleton.is_empty() { "" } else { "mm:ss" }.into());
    }
    let generic = skeleton.ends_with('v');
    let skeleton = skeleton.strip_suffix('v').unwrap_or(skeleton);
    let (hour, minute, second) = if let Some(h) = skeleton.strip_suffix("ms") {
        (h, true, true)
    } else if let Some(h) = skeleton.strip_suffix('m') {
        (h, true, false)
    } else {
        (skeleton, false, false)
    };
    if generic && (!minute || hour == "Bh") {
        return None;
    }
    let mut out = match (hour, japanese) {
        ("H", true) => "H",
        ("h", true) => "aK",
        ("Bh", true) => "BK",
        ("H", false) => "HH",
        ("h" | "Bh", false) => "h",
        _ => return None,
    }
    .to_owned();
    if minute {
        out.push_str(":mm");
        if second {
            out.push_str(":ss");
        }
    } else if japanese {
        out.push('時');
    }
    if !japanese {
        match hour {
            "h" => out.push_str("\u{202f}a"),
            "Bh" => out.push_str(" B"),
            _ => {}
        }
    }
    if generic {
        out.push_str(" v");
    }
    Some(out)
}

fn date_pattern(date: &str, japanese: bool) -> Option<String> {
    if date.is_empty() {
        return Some(String::new());
    }
    if date == "yw" {
        return Some(
            if japanese {
                "Y年第w週"
            } else {
                "'week' w 'of' Y"
            }
            .into(),
        );
    }
    if let Some(quarter) = date
        .strip_prefix('y')
        .filter(|q| matches!(*q, "QQQ" | "QQQQ"))
    {
        return Some(if japanese {
            format!("y{}{quarter}", if quarter == "QQQ" { "/" } else { "年" })
        } else {
            format!("{quarter} y")
        });
    }
    let era = date.starts_with('G');
    let year = date.contains('y');
    let day = date.ends_with('d');
    let month = date.matches('M').count();
    let weekday = date.matches('E').count();
    if date.contains(['Q', 'w'])
        || date.contains("yy")
        || date.contains("GG")
        || date.contains("dd")
        || era && !year
        || weekday > 0 && !day && (year || month > 0)
    {
        return None;
    }
    // Match closest available month/weekday widths before falling back
    // to the stand-alone month form. Era patterns have no numeric GyM.
    let named = month >= 3 || era && month > 0 && (!day || weekday > 0);
    let mut out = String::new();
    if japanese {
        let ideographs = named || !day && (month == 0 || !year) || !year && month == 0;
        if era {
            out.push('G');
        }
        if year {
            out.push_str(if ideographs { "y年" } else { "y/" });
        }
        if month > 0 {
            out.push_str(if ideographs {
                "M月"
            } else if month == 2 && !day {
                "MM"
            } else {
                "M"
            });
        }
        if day {
            out.push_str(if ideographs { "d日" } else { "/d" });
        }
        if weekday > 0 {
            out.push_str(if !day {
                "ccc"
            } else if weekday >= 4 {
                "EEEE"
            } else {
                "(E)"
            });
        }
    } else {
        if weekday > 0 && month > 0 {
            out.push_str("E, ");
        }
        if month > 0 {
            out.push_str(if !year && !day {
                if named { "LLL" } else { "L" }
            } else if !named {
                "M"
            } else if month >= 4 && !era && weekday == 0 && (!year || !day) {
                "MMMM"
            } else {
                "MMM"
            });
        }
        if day {
            if month > 0 {
                out.push(if named { ' ' } else { '/' });
            }
            out.push('d');
        }
        if weekday > 0 && month == 0 {
            out.push_str(if day { " E" } else { "ccc" });
        }
        if year {
            if month > 0 {
                out.push_str(if !named {
                    "/"
                } else if day {
                    ", "
                } else {
                    " "
                });
            }
            out.push('y');
        }
        if era {
            out.push_str(" G");
        }
    }
    Some(out)
}

fn generic_pattern(template: &str, locale: &str) -> Result<String, String> {
    let count = |letter: char| template.matches(letter).count();
    let year = count('y');
    let quarter = count('Q');
    let week = count('w').min(2);
    let period = count('B');
    let month = count('M');
    let day = count('d');
    let weekday = count('E');
    let hour = template
        .chars()
        .find(|c| matches!(c, 'j' | 'H' | 'h' | 'C'));
    let minute = count('m');
    let second = count('s');
    let zone = count('v') + count('z');
    let era = count('G');
    let east = locale.starts_with("zh");
    let mut parts = Vec::new();
    let mut result = String::new();
    if weekday > 0 && !east {
        result.push_str(if weekday >= 4 { "EEEE" } else { "EEE" });
        if year + month + day != 0 {
            result.push_str(", ")
        }
    }
    let y = if year == 2 { "yy" } else { "y" };
    let d = if day == 2 { "dd" } else { "d" };
    let m = "M".repeat(month);
    if east && month >= 3 {
        if year > 0 {
            result.push_str(y);
            result.push('年')
        }
        result.push_str("M月");
        if day > 0 {
            result.push_str("d日")
        }
    } else {
        if east && year > 0 {
            parts.push(y)
        }
        if !east && day > 0 {
            parts.push(d)
        }
        if month > 0 {
            parts.push(&m)
        }
        if east && day > 0 {
            parts.push(d)
        }
        if !east && year > 0 {
            parts.push(y)
        }
        result.push_str(&parts.join(if month >= 3 { " " } else { "/" }));
    }
    if quarter > 0 {
        result.push_str(&"Q".repeat(quarter));
    }
    if week > 0 {
        result.push_str(&"w".repeat(week));
    }
    if era > 0 {
        result.push_str(" G")
    }
    if east && weekday > 0 {
        result.push_str(if weekday >= 4 { "EEEE" } else { "(EEE)" })
    }
    let mut time = Vec::new();
    let ampm = hour == Some('h');
    if hour.is_some() {
        time.push(if ampm {
            "h"
        } else if east {
            "H"
        } else {
            "HH"
        })
    }
    if minute > 0 {
        time.push("mm")
    }
    if second > 0 {
        time.push("ss")
    }
    if !time.is_empty() {
        if !result.is_empty() {
            result.push(' ')
        }
        result.push_str(&time.join(":"));
        if ampm && period == 0 {
            result.push_str(" a")
        }
    }
    if period > 0 {
        if !result.is_empty() {
            result.push(' ')
        }
        result.push_str(if period >= 4 { "BBBB" } else { "B" })
    }
    if zone > 0 {
        result.push_str(if zone >= 4 { " zzzz" } else { " z" })
    }
    if result.is_empty() {
        return Err("Requested template is invalid".into());
    }
    Ok(result)
}
