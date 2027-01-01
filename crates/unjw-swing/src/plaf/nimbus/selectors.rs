//! Resolve names and ancestor paths registered with NimbusLookAndFeel.
use crate::plaf::synth::Region;

#[derive(Default)]
pub struct ComponentPath {
    pub name: Option<String>,
    pub class: String,
    pub region: String,
}
fn builtin(region: &str) -> &'static [&'static str] {
    match region {
        "Panel" => &[
            r#"ColorChooser:"ColorChooser.previewPanelHolder""#,
            r#"OptionPane:"OptionPane.messageArea""#,
            r#"Spinner:"Spinner.editor""#,
        ],
        "Label" => &[
            r#"ColorChooser:"ColorChooser.previewPanelHolder":"OptionPane.label""#,
            r#"ComboBox:"ComboBox.listRenderer""#,
            r#"ComboBox:"ComboBox.renderer""#,
            r#"List:"List.cellRenderer""#,
            r#"OptionPane:"OptionPane.messageArea":"OptionPane.label""#,
            r#"Table:"Table.cellRenderer""#,
            r#"TableHeader:"TableHeader.renderer""#,
            r#"Tree:"Tree.cellRenderer""#,
        ],
        "TextField" => &[
            r#"ComboBox:"ComboBox.textField""#,
            r#""Table.editor""#,
            r#""Tree.cellEditor""#,
        ],
        "ArrowButton" => &[
            r#"ComboBox:"ComboBox.arrowButton""#,
            r#"ScrollBar:"ScrollBar.button""#,
            r#"Spinner:"Spinner.previousButton""#,
            r#"Spinner:"Spinner.nextButton""#,
        ],
        "ScrollPane" => &[r#""ComboBox.scrollPane""#],
        "InternalFrameTitlePane" => &["InternalFrame:InternalFrameTitlePane"],
        "Button" => &[
            r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.menuButton""#,
            r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.iconifyButton""#,
            r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.maximizeButton""#,
            r#"InternalFrame:InternalFrameTitlePane:"InternalFrameTitlePane.closeButton""#,
            "ToolBar:Button",
        ],
        "Menu" => &["MenuBar:Menu"],
        "MenuItemAccelerator" => &[
            "MenuBar:Menu:MenuItemAccelerator",
            "MenuItem:MenuItemAccelerator",
            "RadioButtonMenuItem:MenuItemAccelerator",
            "CheckBoxMenuItem:MenuItemAccelerator",
            "Menu:MenuItemAccelerator",
        ],
        "Separator" => &[r#"OptionPane:"OptionPane.separator""#],
        "ScrollBarThumb" => &["ScrollBar:ScrollBarThumb"],
        "ScrollBarTrack" => &["ScrollBar:ScrollBarTrack"],
        "SliderThumb" => &["Slider:SliderThumb"],
        "SliderTrack" => &["Slider:SliderTrack"],
        "FormattedTextField" => &[r#"Spinner:Panel:"Spinner.formattedTextField""#],
        "SplitPaneDivider" => &["SplitPane:SplitPaneDivider"],
        "TabbedPaneTab" => &["TabbedPane:TabbedPaneTab"],
        "TabbedPaneTabArea" => &["TabbedPane:TabbedPaneTabArea"],
        "TabbedPaneContent" => &["TabbedPane:TabbedPaneContent"],
        "ToggleButton" => &["ToolBar:ToggleButton"],
        "TreeCell" => &["Tree:TreeCell"],
        _ => &[],
    }
}
fn parts(prefix: &str) -> Vec<&str> {
    let mut quoted = false;
    let mut brackets = 0usize;
    let mut parts: Vec<_> = prefix
        .split(|ch| {
            match ch {
                '"' => quoted = !quoted,
                '[' => brackets += 1,
                ']' => brackets = brackets.saturating_sub(1),
                _ => {}
            }
            ch == ':' && !quoted && brackets == 0
        })
        .collect();
    // Renderers are often children of a CellRendererPane rather than
    // descendants of the list/table described in the defaults key.
    if ["cellRenderer\"", "renderer\"", "listRenderer\""]
        .iter()
        .any(|suffix| prefix.ends_with(suffix))
    {
        parts.drain(..parts.len() - 1);
    }
    parts
}
pub fn max_depth(region: &str, custom: &[String]) -> usize {
    builtin(region)
        .iter()
        .copied()
        .chain(custom.iter().map(String::as_str))
        .map(|s| parts(s).len())
        .max()
        .unwrap_or_default()
}
pub fn resolve<'a>(region: &'a str, custom: &'a [String], ancestors: &[ComponentPath]) -> &'a str {
    let mut best = (1, false);
    let mut prefix = region;
    'candidate: for candidate in builtin(region)
        .iter()
        .copied()
        .chain(custom.iter().map(String::as_str))
    {
        let components = parts(candidate);
        let rank = (
            components.len(),
            components.iter().any(|p| p.starts_with('"')),
        );
        if rank <= best {
            continue;
        }
        let mut index = 0;
        for part in components.iter().rev() {
            let Some(node) = ancestors.get(index) else {
                continue 'candidate;
            };
            if let Some(name) = part.strip_prefix('"').and_then(|p| p.strip_suffix('"')) {
                if node.name.as_deref() != Some(name) {
                    continue 'candidate;
                }
            } else if *part == region && Region::new(part).subregion {
                continue;
            } else if *part != node.region
                && Some(*part) != node.class.strip_prefix("javax.swing.J")
                && *part != node.class
                && *part != node.class.replace('.', "_")
            {
                continue 'candidate;
            }
            index += 1;
        }
        prefix = candidate;
        best = rank;
    }
    prefix
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chooses_specific_parent_even_when_another_name_also_matches() {
        let path = [
            ComponentPath {
                name: Some("save:copy".into()),
                region: "Button".into(),
                ..Default::default()
            },
            ComponentPath {
                region: "ToolBar".into(),
                ..Default::default()
            },
        ];
        let list = vec![r#""save:copy""#.into(), r#"ToolBar:"save:copy""#.into()];
        assert_eq!(resolve("Button", &list, &path), list[1]);
        assert_eq!(resolve("Button", &list, &path[..1]), list[0]);
        assert_eq!(resolve("Button", &[], &path), "ToolBar:Button");
    }
}
