//! Synth style documents. The host resolves image resources and Java patterns.
use super::*;
use crate::{
    defaults::UIDefaults,
    plaf::nimbus::{ImageScalingHelper, PaintType},
};
type Attrs = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, String>;
pub type Matcher = Rc<dyn Fn(&str) -> bool>;
pub trait SynthResources {
    fn image(&self, path: &str) -> Result<(usize, Dimension)>;
    fn draw(&self, g: &mut dyn Graphics, image: usize, source: Rectangle, dest: Rectangle);
    fn pattern(&self, key: &str) -> Result<Matcher>;
}
pub struct ImagePainter {
    pub image: usize,
    pub size: Dimension,
    pub source: Insets,
    pub destination: Insets,
    pub center: bool,
    pub stretch: bool,
    pub paint_center: bool,
}
impl ImagePainter {
    pub fn paint(&self, resources: &dyn SynthResources, g: &mut dyn Graphics, r: Rectangle) {
        let mode = if self.center {
            PaintType::Center
        } else if self.stretch {
            PaintType::Paint9Stretch
        } else {
            PaintType::Paint9Tile
        };
        let mask = ImageScalingHelper::PAINT_ALL
            | if self.paint_center {
                0
            } else {
                ImageScalingHelper::PAINT_CENTER
            };
        ImageScalingHelper::paint(
            self.size,
            r,
            self.source,
            self.destination,
            mode,
            mask,
            |s, d| resources.draw(g, self.image, s, d),
        )
    }
}
pub type ParsedSynthStyle = SynthStyle;
pub type DefaultSynthStyle = SynthStyle;
#[derive(Default)]
pub struct SynthLookAndFeel {
    pub factory: DefaultSynthStyleFactory,
    pub defaults: UIDefaults,
    pub painters: Vec<ImagePainter>,
    pub input_maps: BTreeMap<String, BTreeMap<String, String>>,
}
impl SynthLookAndFeel {
    pub fn load(xml: &str, res: &dyn SynthResources) -> Result<Self> {
        SynthParser::default().parse(xml, res)
    }
    pub fn style(&self, c: &JComponent, region: &Region) -> SynthStyle {
        self.factory.style(c, region)
    }
    pub fn painter<'a>(&'a self, resources: &'a dyn SynthResources) -> ParsedPainter<'a> {
        ParsedPainter {
            laf: self,
            resources,
            direction: None,
        }
    }
}
pub struct ParsedPainter<'a> {
    pub laf: &'a SynthLookAndFeel,
    pub resources: &'a dyn SynthResources,
    pub direction: Option<&'a str>,
}
impl SynthPainter for ParsedPainter<'_> {
    fn paint(&self, ctx: &SynthContext<'_>, part: PaintPart, g: &mut dyn Graphics, r: Rectangle) {
        let method = format!("{}{:?}", ctx.region.name, part).to_ascii_lowercase();
        let key = format!("painter.{method}");
        let specific = self
            .direction
            .map(|d| format!("{key}.{}", d.to_ascii_lowercase()));
        let painter = specific
            .as_deref()
            .and_then(|k| ctx.get(k))
            .or_else(|| ctx.get(&key))
            .or_else(|| ctx.get("painter"));
        if let Some(Value::Painter(id)) = painter {
            if let Some(p) = self.laf.painters.get(*id) {
                p.paint(self.resources, g, r)
            }
        }
    }
}
fn attr<'a>(a: &'a Attrs, k: &str) -> Result<&'a str> {
    a.get(k)
        .map(String::as_str)
        .ok_or_else(|| format!("Missing {k}"))
}
fn int(v: &str) -> Result<i32> {
    v.parse().map_err(|_| format!("Invalid integer {v}"))
}
fn yes(s: &str) -> bool {
    s.eq_ignore_ascii_case("true")
}
fn flag(a: &Attrs, k: &str, default: bool) -> bool {
    a.get(k).map_or(default, |v| yes(v))
}
fn insets(v: &str) -> Result<Insets> {
    let nums = v.split_whitespace().map(int).collect::<Result<Vec<_>>>()?;
    let [top, left, bottom, right] = nums[..] else {
        return Err("Expected four inset values".into());
    };
    Ok(Insets {
        top,
        left,
        bottom,
        right,
    })
}
fn color(s: &str) -> Result<u32> {
    if let Some(hex) = s.strip_prefix('#').filter(|h| h.len() <= 8) {
        let rgb = u32::from_str_radix(hex, 16).map_err(|_| format!("Invalid color {s}"))?;
        return Ok(if hex.len() <= 6 {
            rgb | 0xff000000
        } else {
            rgb
        });
    }
    let rgb = match s.to_ascii_lowercase().as_str() {
        "white" => 0xffffff,
        "black" => 0,
        "red" => 0xff0000,
        "green" => 0xff00,
        "blue" => 0xff,
        "yellow" => 0xffff00,
        "gray" => 0x808080,
        "lightgray" | "light_gray" => 0xc0c0c0,
        "darkgray" | "dark_gray" => 0x404040,
        "cyan" => 0xffff,
        "magenta" => 0xff00ff,
        "orange" => 0xffc800,
        "pink" => 0xffafaf,
        _ => return Err(format!("Unknown color {s}")),
    };
    Ok(rgb | 0xff000000)
}
fn state_mask(value: &str) -> Result<u32> {
    let mut mask = 0;
    for token in value.split_whitespace() {
        mask |= match token.to_ascii_uppercase().as_str() {
            "ENABLED" => SynthConstants::ENABLED,
            "DISABLED" => SynthConstants::DISABLED,
            "MOUSE_OVER" => SynthConstants::MOUSE_OVER,
            "SELECTED" => SynthConstants::SELECTED,
            "PRESSED" => SynthConstants::PRESSED,
            "FOCUSED" => SynthConstants::FOCUSED,
            "DEFAULT" => SynthConstants::DEFAULT,
            "AND" => 0,
            _ => return Err(format!("Invalid state {token}")),
        }
    }
    Ok(mask)
}

#[derive(Default)]
pub struct SynthParser {
    laf: SynthLookAndFeel,
    values: BTreeMap<String, Value>,
    styles: BTreeMap<String, Rc<SynthStyle>>,
    states: BTreeMap<String, StateInfo>,
    style: Option<SynthStyle>,
    state: Option<StateInfo>,
    map: Option<String>,
}
impl SynthParser {
    fn value(&self, id: &str) -> Result<Value> {
        self.values
            .get(id)
            .cloned()
            .ok_or_else(|| format!("Unknown id {id}"))
    }
    fn register(&mut self, a: &Attrs, value: Value) -> Result<()> {
        if let Some(id) = a.get("id") {
            if self.values.insert(id.clone(), value).is_some() {
                return Err(format!("Duplicate id {id}"));
            }
        }
        Ok(())
    }
    fn insert(&mut self, key: String, value: Value) {
        if let Some(s) = &mut self.state {
            s.values.insert(key, value);
        } else if let Some(s) = &mut self.style {
            s.defaults.insert(key, value);
        }
    }
    fn property(&self, a: &Attrs) -> Result<Value> {
        let v = attr(a, "value")?;
        Ok(
            match a
                .get("type")
                .map_or("idref", String::as_str)
                .to_ascii_lowercase()
                .as_str()
            {
                "idref" => self.value(v)?,
                "boolean" => Value::Boolean(yes(v)),
                "integer" => Value::Integer(int(v)?),
                "string" => Value::Text(v.into()),
                "insets" => Value::Insets(insets(v)?),
                "dimension" => {
                    let mut it = v.split_whitespace();
                    Value::Dimension(Dimension::new(
                        int(it.next().unwrap_or(""))?,
                        int(it.next().unwrap_or(""))?,
                    ))
                }
                other => return Err(format!("Invalid property type {other}")),
            },
        )
    }
    fn open(&mut self, tag: &str, a: &Attrs, res: &dyn SynthResources) -> Result<()> {
        let reference = a.get("idref");
        match tag {
            "synth" => {}
            "style" => {
                if self.style.is_some() {
                    return Err("Nested style".into());
                }
                self.style = Some(if let Some(id) = a.get("clone") {
                    self.styles.get(id).ok_or("Unknown style")?.as_ref().clone()
                } else {
                    Default::default()
                })
            }
            "state" => {
                if self.state.is_some() || self.style.is_none() {
                    return Err("Invalid state nesting".into());
                }
                let mut s = if let Some(id) = reference.or_else(|| a.get("clone")) {
                    self.states.get(id).ok_or("Unknown state")?.clone()
                } else {
                    StateInfo::default()
                };
                if let Some(v) = a.get("value") {
                    s.mask = state_mask(v)?
                }
                self.state = Some(s)
            }
            "opaque" => self.style.as_mut().ok_or("Missing style")?.opaque = flag(a, "value", true),
            "color" => {
                let rgb = if let Some(id) = reference {
                    let Value::Color(v) = self.value(id)? else {
                        return Err("Expected color".into());
                    };
                    v
                } else {
                    color(attr(a, "value")?)?
                };
                self.register(a, Value::Color(rgb))?;
                if let Some(types) = a.get("type") {
                    let state = self.state.as_mut().ok_or("Missing state")?;
                    for name in types.split_whitespace() {
                        let key = match name.to_ascii_uppercase().as_str() {
                            "BACKGROUND" => ColorType::Background,
                            "FOREGROUND" => ColorType::Foreground,
                            "TEXT_FOREGROUND" => ColorType::TextForeground,
                            "TEXT_BACKGROUND" => ColorType::TextBackground,
                            "FOCUS" => ColorType::Focus,
                            _ => return Err(format!("Unknown color type {name}")),
                        };
                        state.colors.insert(key, rgb);
                    }
                }
            }
            "insets" => {
                let v = if let Some(id) = reference {
                    let Value::Insets(v) = self.value(id)? else {
                        return Err("Expected insets".into());
                    };
                    v
                } else {
                    let edge = |k| a.get(k).map_or(Ok(0), |v| int(v));
                    Insets {
                        top: edge("top")?,
                        left: edge("left")?,
                        bottom: edge("bottom")?,
                        right: edge("right")?,
                    }
                };
                self.register(a, Value::Insets(v))?;
                if let Some(s) = &mut self.style {
                    s.insets = v
                }
            }
            "font" => {
                let font = if let Some(id) = reference {
                    self.value(id)?
                } else {
                    let mut style = 0;
                    if let Some(v) = a.get("style") {
                        for s in v.split_whitespace() {
                            style |= match s.to_ascii_uppercase().as_str() {
                                "BOLD" => 1,
                                "ITALIC" => 2,
                                _ => 0,
                            }
                        }
                    }
                    Value::Font {
                        family: attr(a, "name")?.into(),
                        size: int(attr(a, "size")?)?,
                        style,
                    }
                };
                if !matches!(font, Value::Font { .. }) {
                    return Err("Expected font".into());
                }
                self.register(a, font.clone())?;
                self.insert("font".into(), font)
            }
            "property" | "defaultsProperty" => {
                let key = attr(a, "key")?;
                let value = self.property(a)?;
                if tag == "defaultsProperty" {
                    self.laf.defaults.put(key, Some(value));
                } else {
                    self.insert(key.into(), value)
                }
            }
            "imageIcon" => {
                let (id, _) = res.image(attr(a, "path")?)?;
                self.register(a, Value::Icon(id))?
            }
            "imagePainter" | "painter" => {
                let value = if let Some(id) = reference {
                    self.value(id)?
                } else {
                    let center = flag(a, "center", false);
                    if center
                        && [
                            "sourceInsets",
                            "destinationInsets",
                            "stretch",
                            "paintCenter",
                        ]
                        .iter()
                        .any(|&k| a.contains_key(k))
                    {
                        return Err("Centered image cannot use slices".into());
                    }
                    let source = if center {
                        Insets::default()
                    } else {
                        insets(attr(a, "sourceInsets")?)?
                    };
                    let destination = a
                        .get("destinationInsets")
                        .map_or(Ok(source), |v| insets(v))?;
                    let (image, size) = res.image(attr(a, "path")?)?;
                    let id = self.laf.painters.len();
                    self.laf.painters.push(ImagePainter {
                        image,
                        size,
                        center,
                        source,
                        destination,
                        stretch: flag(a, "stretch", true),
                        paint_center: flag(a, "paintCenter", true),
                    });
                    Value::Painter(id)
                };
                if !matches!(value, Value::Painter(_)) {
                    return Err("Expected painter".into());
                }
                self.register(a, value.clone())?;
                let mut key = "painter".to_owned();
                for field in ["method", "direction"] {
                    if let Some(v) = a.get(field) {
                        key.push('.');
                        key.push_str(&v.to_ascii_lowercase())
                    }
                }
                self.insert(key, value)
            }
            "bind" => {
                let style = self
                    .styles
                    .get(attr(a, "style")?)
                    .ok_or("Unknown style")?
                    .clone();
                let by_region = match attr(a, "type")?.to_ascii_lowercase().as_str() {
                    "name" => false,
                    "region" => true,
                    _ => return Err("Invalid binding type".into()),
                };
                let mut key = attr(a, "key")?.to_owned();
                if by_region {
                    key.make_ascii_lowercase()
                }
                let matcher = res.pattern(&key)?;
                self.laf.factory.associations.push(StyleAssociation {
                    matcher,
                    by_region,
                    style,
                })
            }
            "inputMap" => {
                let id = attr(a, "id")?.to_owned();
                self.laf.input_maps.insert(id.clone(), BTreeMap::new());
                self.map = Some(id.clone());
                self.register(a, Value::Text(id))?
            }
            "bindKey" => {
                let id = self.map.as_ref().ok_or("Missing input map")?;
                self.laf
                    .input_maps
                    .get_mut(id)
                    .unwrap()
                    .insert(attr(a, "key")?.into(), attr(a, "action")?.into());
            }
            _ => return Err(format!("Unsupported Synth element {tag}")),
        }
        Ok(())
    }
    fn close(&mut self, tag: &str, id: Option<String>) -> Result<()> {
        match tag {
            "style" => {
                let style = self.style.take().ok_or("Missing style")?;
                if let Some(id) = id {
                    self.styles.insert(id, Rc::new(style));
                }
            }
            "state" => {
                let state = self.state.take().ok_or("Missing state")?;
                if let Some(id) = id {
                    self.states.insert(id, state.clone());
                }
                self.style
                    .as_mut()
                    .ok_or("Missing style")?
                    .states
                    .push(state)
            }
            "inputMap" => self.map = None,
            _ => {}
        }
        Ok(())
    }
    pub fn parse(mut self, mut xml: &str, res: &dyn SynthResources) -> Result<SynthLookAndFeel> {
        let mut stack: Vec<(String, Option<String>)> = Vec::new();
        let mut root = false;
        xml = xml.trim_start_matches('\u{feff}');
        loop {
            xml = xml.trim_start();
            if xml.is_empty() {
                break;
            }
            if let Some(comment) = xml.strip_prefix("<!--") {
                xml = comment.split_once("-->").ok_or("Unclosed comment")?.1;
                continue;
            }
            if let Some(header) = xml.strip_prefix("<?") {
                xml = header.split_once("?>").ok_or("Unclosed instruction")?.1;
                continue;
            }
            xml = xml.strip_prefix('<').ok_or("Expected element")?;
            if let Some(end) = xml.strip_prefix('/') {
                let (tag, rest) = end.split_once('>').ok_or("Missing closing bracket")?;
                let (name, id) = stack.pop().ok_or("Unexpected closing tag")?;
                if tag.trim() != name {
                    return Err(format!("Mismatched closing tag {tag}"));
                }
                self.close(&name, id)?;
                xml = rest;
                continue;
            }
            let tag = word(&mut xml)?;
            if stack.is_empty() {
                if root || tag != "synth" {
                    return Err("Expected one synth root".into());
                }
                root = true
            }
            let mut attrs = Attrs::new();
            loop {
                xml = xml.trim_start();
                if xml.starts_with('>') || xml.starts_with("/>") {
                    break;
                }
                let key = word(&mut xml)?;
                xml = xml
                    .trim_start()
                    .strip_prefix('=')
                    .ok_or("Expected attribute value")?
                    .trim_start();
                let q = xml
                    .chars()
                    .next()
                    .filter(|c| matches!(c, '\'' | '"'))
                    .ok_or("Expected quoted attribute")?;
                let (value, rest) = xml[1..].split_once(q).ok_or("Unclosed attribute")?;
                if attrs.insert(key.to_owned(), unescape(value)?).is_some() {
                    return Err(format!("Duplicate attribute {key}"));
                }
                xml = rest
            }
            self.open(tag, &attrs, res)?;
            let id = attrs.remove("id");
            if let Some(rest) = xml.strip_prefix("/>") {
                self.close(tag, id)?;
                xml = rest
            } else {
                stack.push((tag.to_string(), id));
                xml = &xml[1..]
            }
        }
        if !root || !stack.is_empty() {
            return Err("Incomplete Synth document".into());
        }
        Ok(self.laf)
    }
}
fn word<'a>(input: &mut &'a str) -> Result<&'a str> {
    let n = input
        .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-' | '.' | ':'))
        .unwrap_or(input.len());
    if n == 0 {
        return Err("Expected name".into());
    }
    let (name, rest) = input.split_at(n);
    *input = rest;
    Ok(name)
}
fn unescape(mut s: &str) -> Result<String> {
    let mut out = String::new();
    while let Some((before, entity)) = s.split_once('&') {
        out.push_str(before);
        let (key, rest) = entity.split_once(';').ok_or("Unclosed entity")?;
        out.push(match key {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let num = if let Some(v) = key.strip_prefix("#x") {
                    u32::from_str_radix(v, 16)
                } else {
                    key.strip_prefix('#').ok_or("Unknown entity")?.parse()
                };
                num.ok()
                    .and_then(char::from_u32)
                    .ok_or("Invalid character reference")?
            }
        });
        s = rest
    }
    out.push_str(s);
    Ok(out)
}
