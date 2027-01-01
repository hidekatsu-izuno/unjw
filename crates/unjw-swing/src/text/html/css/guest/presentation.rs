//! HTML presentation hints are lower priority than inline CSS.
use super::Attributes;
pub(super) fn translate(key: &str, value: &str) -> Attributes {
    let mut result = Attributes::new();
    let Some((tag, attribute)) = key.split_once('.') else {
        return result;
    };
    let mut v = value;
    let mapped: &[&str] = match attribute {
        "color" | "text" => &["color"],
        "clear" => &["clear"],
        "background" if !value.trim().is_empty() => &["background-image"],
        "bgcolor" => &["background-color"],
        "width" => &["width"],
        "height" => &["height"],
        "border" => {
            if matches!(tag, "td" | "th") {
                if !matches!(value, "" | "#DEFAULT")
                    && value.parse::<i32>().unwrap_or_default() <= 0
                {
                    return result;
                }
                v = "1";
            }
            if tag == "table" {
                if matches!(value, "" | "#DEFAULT") {
                    v = "1"
                } else if value.parse::<i32>().unwrap_or_default() <= 0 {
                    return result;
                }
            }
            &[
                "border-top-width",
                "border-right-width",
                "border-bottom-width",
                "border-left-width",
            ]
        }
        "cellpadding" if tag == "td" || tag == "th" => &[
            "padding-top",
            "padding-right",
            "padding-bottom",
            "padding-left",
        ],
        "cellpadding" => &["padding"],
        "cellspacing" => &["border-spacing"],
        "marginwidth" => &["margin-left", "margin-right"],
        "marginheight" => &["margin-top", "margin-bottom"],
        "hspace" => &["padding-left", "padding-right"],
        "vspace" => &["padding-top", "padding-bottom"],
        "face" => &["font-family"],
        "size" if matches!(tag, "font" | "basefont") => &["font-size"],
        "valign" | "align" if tag == "caption" && matches!(value, "top" | "bottom") => {
            &["caption-side"]
        }
        "valign" => &["vertical-align"],
        "align" if tag != "table" => &["text-align"],
        "type" => {
            v = match value {
                "1" => "decimal",
                "a" => "lower-alpha",
                "A" => "upper-alpha",
                "i" => "lower-roman",
                "I" => "upper-roman",
                s => s,
            };
            &["list-style-type"]
        }
        "nowrap" => {
            v = "nowrap";
            &["white-space"]
        }
        _ => &[],
    };
    for name in mapped {
        result.insert((*name).into(), v.into());
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_and_font_context() {
        assert_eq!(translate("table.border", "#DEFAULT").len(), 4);
        assert!(translate("table.border", "0").is_empty());
        assert_eq!(translate("td.cellpadding", "4").len(), 4);
        assert_eq!(translate("font.size", "5")["font-size"], "5");
        assert!(translate("hr.size", "5").is_empty());
        assert_eq!(
            translate("caption.align", "bottom")["caption-side"],
            "bottom"
        );
    }
}
