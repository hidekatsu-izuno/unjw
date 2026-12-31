//! Vector data uses Nimbus design coordinates. Bézier handles are offsets
//! from anchors, scaled independently in each of the nine stretch regions.
use super::*;
use std::{collections::HashMap, sync::OnceLock};
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Shape {
    Rect(usize),
    Round(usize),
    Oval(usize),
    Path(usize),
}
#[derive(Clone, Copy)]
pub(super) enum Ink {
    Color(usize),
    Gradient(usize),
    Radial(usize),
    Custom(u32),
}
enum Vertex {
    Move([f32; 2]),
    Line([f32; 2]),
    Curve([f32; 10]),
    Close,
}
enum Outline {
    Box([f32; 4], f32),
    Ellipse([f32; 4]),
    Curve(Vec<Vertex>),
}
#[derive(Clone, Copy)]
enum Source {
    Palette(usize),
    Component(usize),
}
impl Source {
    fn parse(s: &str) -> Self {
        match s.strip_prefix('@') {
            Some(i) => Self::Component(i.parse().unwrap()),
            None => Self::Palette(s.parse().unwrap()),
        }
    }
}
struct Ramp {
    axis: [f32; 4],
    stops: Vec<(f32, Source, Option<Source>)>,
}
#[derive(Default)]
struct Design {
    shapes: HashMap<Shape, Outline>,
    ramps: HashMap<(bool, usize), Ramp>,
}
fn designs() -> &'static HashMap<&'static str, Design> {
    static ALL: OnceLock<HashMap<&str, Design>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut result = HashMap::new();
        let mut name = "";
        for line in include_str!("../../../../resources/nimbus-art.txt").lines() {
            if line.starts_with('[') {
                name = &line[1..line.len() - 1];
                continue;
            }
            let d = result.entry(name).or_insert_with(Design::default);
            let mut it = line.split_ascii_whitespace();
            let key = it.next().unwrap();
            let (kind, no) = key.split_at(key.find(|c: char| c.is_ascii_digit()).unwrap());
            let id = no.parse().unwrap();
            let mut number = || it.next().unwrap().parse::<f32>().unwrap();
            let (key, shape) = match kind {
                "Gradient" | "RadialGradient" => {
                    let radial = kind == "RadialGradient";
                    let axis = [
                        number(),
                        number(),
                        number(),
                        if radial { 0. } else { number() },
                    ];
                    let stops = it
                        .map(|s| {
                            let (at, colors) = s.split_once(':').unwrap();
                            let mut colors = colors.split('/');
                            (
                                at.parse().unwrap(),
                                Source::parse(colors.next().unwrap()),
                                colors.next().map(Source::parse),
                            )
                        })
                        .collect();
                    d.ramps.insert((radial, id), Ramp { axis, stops });
                    continue;
                }
                "Path" => {
                    let mut vertices = vec![];
                    while let Some(op) = it.next() {
                        let mut num = || it.next().unwrap().parse().unwrap();
                        vertices.push(match op {
                            "M" => Vertex::Move([num(), num()]),
                            "L" => Vertex::Line([num(), num()]),
                            "C" => Vertex::Curve(std::array::from_fn(|_| num())),
                            "Z" => Vertex::Close,
                            _ => unreachable!(),
                        })
                    }
                    (Shape::Path(id), Outline::Curve(vertices))
                }
                "Rect" => (
                    Shape::Rect(id),
                    Outline::Box(std::array::from_fn(|_| number()), 0.),
                ),
                "RoundRect" => (
                    Shape::Round(id),
                    Outline::Box(std::array::from_fn(|_| number()), number()),
                ),
                "Ellipse" => (
                    Shape::Oval(id),
                    Outline::Ellipse(std::array::from_fn(|_| number())),
                ),
                _ => unreachable!(),
            };
            d.shapes.insert(key, shape);
        }
        result
    })
}
pub(super) struct Artwork<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    name: &'static str,
    design: &'static Design,
    components: Vec<u32>,
}
impl<'a, 'b> Artwork<'a, 'b> {
    pub(super) fn new(canvas: &'a mut Canvas<'b>, name: &'static str) -> Self {
        Self {
            canvas,
            name,
            design: &designs()[name],
            components: vec![],
        }
    }
    pub(super) fn components(&mut self, indices: &[usize], color: Option<u32>) {
        let mut p = Palette::new(self.name, self.canvas.defaults);
        self.components = indices.iter().map(|&i| p.component(i, color)).collect();
    }
    pub(super) fn fill(&mut self, shape: Shape, ink: Ink) {
        let c = &mut self.canvas;
        let outline = &self.design.shapes[&shape];
        let mut path = Vec::new();
        let bounds = match outline {
            Outline::Box(r, _) | Outline::Ellipse(r) => c.bounds(*r),
            Outline::Curve(vertices) => {
                let g = c.geometry;
                let anchor = |x, dx, y, dy| {
                    [
                        g.decode_anchor_x(x, dx).unwrap(),
                        g.decode_anchor_y(y, dy).unwrap(),
                    ]
                };
                let (mut left, mut top, mut right, mut bottom) = (
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                );
                let mut include = |[x, y]: [f32; 2]| {
                    left = left.min(x);
                    right = right.max(x);
                    top = top.min(y);
                    bottom = bottom.max(y);
                    [x, y]
                };
                for v in vertices {
                    path.push(match *v {
                        Vertex::Move([x, y]) => Segment::Move(include(c.point(x, y))),
                        Vertex::Line([x, y]) => Segment::Line(include(c.point(x, y))),
                        Vertex::Curve([x, y, u, v, a, b, s, t, m, n]) => Segment::Curve([
                            include(anchor(x, y, u, v)),
                            include(anchor(a, b, s, t)),
                            include(c.point(m, n)),
                        ]),
                        Vertex::Close => Segment::Close,
                    })
                }
                [left, top, right - left, bottom - top]
            }
        };
        let stops: Vec<_>;
        let paint = match ink {
            Ink::Custom(color) => Paint::Solid(color),
            Ink::Color(i) => Paint::Solid(Palette::new(self.name, c.defaults).color(i)),
            Ink::Gradient(i) | Ink::Radial(i) => {
                let radial = matches!(ink, Ink::Radial(_));
                let ramp = &self.design.ramps[&(radial, i)];
                let mut p = Palette::new(self.name, c.defaults);
                let mut resolve = |s| match s {
                    Source::Palette(i) => p.color(i),
                    Source::Component(i) => self.components[i],
                };
                stops = ramp
                    .stops
                    .iter()
                    .map(|&(at, a, b)| {
                        let color = resolve(a);
                        (at, b.map_or(color, |b| derive_argb(color, resolve(b), 0.5)))
                    })
                    .collect();
                let [x, y, w, h] = bounds;
                let [u, v, s, t] = ramp.axis;
                let from = [x + w * u, y + h * v];
                if radial {
                    Paint::Radial {
                        center: from,
                        radius: s,
                        stops: &stops,
                    }
                } else {
                    let mut to = [x + w * s, y + h * t];
                    if from == to {
                        to[1] += 0.00001
                    }
                    Paint::Linear {
                        from,
                        to,
                        stops: &stops,
                    }
                }
            }
        };
        match outline {
            Outline::Box(_, r) => c.graphics.rectangle(bounds, *r, paint),
            Outline::Ellipse(_) => c.graphics.ellipse(bounds, paint),
            Outline::Curve(_) => c.graphics.path(&path, paint),
        }
    }
}
