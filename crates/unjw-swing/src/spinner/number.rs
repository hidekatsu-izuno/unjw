//! Default decimal display for numeric spinners. Hosts with a different
//! locale can install their own Format through install_number_editor.
use super::*;
use crate::text::formatter::{FormatField, FormattedValue};
use std::str::FromStr;

pub(super) struct Decimal;
impl<T: FromStr + std::fmt::Display> Format<T> for Decimal {
    fn parse(&self, text: &[u16]) -> Result<T, ParseException> {
        let text = String::from_utf16(text).map_err(|_| ParseException(0))?;
        let text = text.replace(',', "").replace('∞', "inf");
        text.parse().map_err(|_| ParseException(0))
    }
    fn format(&self, value: &T) -> Result<FormattedValue, ParseException> {
        use FormatField::*;
        let mut text = format!("{value:.3}");
        if text.contains('.') {
            text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
        }
        let mut units = Vec::new();
        let mut fields = Vec::new();
        let unsigned = if let Some(magnitude) = text.strip_prefix('-') {
            units.push(45);
            fields.push((0..1, Sign));
            magnitude
        } else {
            &text
        };
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let start = units.len();
        if whole == "inf" {
            units.push(0x221e)
        } else {
            for (i, digit) in whole.encode_utf16().enumerate() {
                if i > 0 && (whole.len() - i) % 3 == 0 {
                    fields.push((units.len()..units.len() + 1, GroupingSeparator));
                    units.push(44)
                }
                units.push(digit)
            }
        }
        fields.push((start..units.len(), Integer));
        if !fraction.is_empty() {
            fields.push((units.len()..units.len() + 1, DecimalSeparator));
            units.push(46);
            let start = units.len();
            units.extend(fraction.encode_utf16());
            fields.push((start..units.len(), Fraction))
        }
        Ok(FormattedValue { units, fields })
    }
}
