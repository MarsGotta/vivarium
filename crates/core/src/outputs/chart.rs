//! A `grafica` fence drawn for a file (P20, P27): bars, a line, a ring or one figure, as plain
//! shapes that the HTML writes as SVG and the PDF as its own strokes. A fence that cannot be drawn
//! is shown as its words, never left out.

/// The width of a drawing, which is the width of the PDF's text.
pub(super) const WIDTH: f64 = 268.0;
/// The greys of green a drawing is filled with, from full to faint.
pub(super) const SHADES: [(f64, f64, f64); 4] = [
    (0.33, 0.42, 0.27),
    (0.55, 0.63, 0.48),
    (0.72, 0.78, 0.66),
    (0.85, 0.88, 0.81),
];

/// Where a text stands against its point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Anchor {
    Start,
    Middle,
    End,
}

/// One shape, measured from the top left of the drawing.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    Area {
        points: Vec<(f64, f64)>,
        shade: usize,
    },
    Stroke(Vec<(f64, f64)>),
    Label {
        at: (f64, f64),
        text: String,
        size: f64,
        anchor: Anchor,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Drawing {
    pub(super) height: f64,
    pub(super) shapes: Vec<Shape>,
}

/// One `name: value` line of `datos:`.
struct Point {
    name: String,
    said: String,
    value: f64,
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name == key).then(|| value.trim())
    })
}

/// A number as it is written by hand, with a comma or a point for its decimals.
fn number(said: &str) -> Option<f64> {
    let plain = said.strip_prefix('-').unwrap_or(said);
    let (whole, decimals) = plain
        .split_once(['.', ','])
        .map_or((plain, None), |(w, d)| (w, Some(d)));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    (digits(whole) && decimals.is_none_or(digits))
        .then(|| said.replace(',', ".").parse().ok())
        .flatten()
}

/// The rows under `datos:`, or nothing when one of them says something no chart can show.
fn points(text: &str) -> Option<Vec<Point>> {
    let mut rows = text.lines().skip_while(|line| !line.starts_with("datos:"));
    rows.next()?;
    let mut points = Vec::new();
    for row in rows.filter(|row| !row.trim().is_empty()) {
        let (name, said) = row.strip_prefix([' ', '\t'])?.rsplit_once(':')?;
        let value = number(said.trim()).filter(|value| *value >= 0.0)?;
        points.push(Point {
            name: name.trim().to_owned(),
            said: said.trim().to_owned(),
            value,
        });
    }
    (!points.is_empty()).then_some(points)
}

fn label(at: (f64, f64), text: &str, size: f64, anchor: Anchor) -> Shape {
    Shape::Label {
        at,
        text: text.to_owned(),
        size,
        anchor,
    }
}

fn area(left: f64, top: f64, width: f64, height: f64, shade: usize) -> Shape {
    let (right, bottom) = (left + width, top + height);
    Shape::Area {
        points: vec![(left, top), (right, top), (right, bottom), (left, bottom)],
        shade,
    }
}

fn largest(points: &[Point]) -> f64 {
    points
        .iter()
        .map(|point| point.value)
        .fold(0.0, f64::max)
        .max(f64::MIN_POSITIVE)
}

/// Bars lying down: the name, the bar and what it says, a row each.
fn lying(points: &[Point], top: f64) -> Drawing {
    let most = largest(points);
    let mut shapes = Vec::new();
    let mut y = top;
    for point in points {
        let width = 130.0 * point.value / most;
        let shade = usize::from(point.value < most);
        shapes.push(label((84.0, y + 10.0), &point.name, 9.0, Anchor::End));
        shapes.push(area(90.0, y + 2.0, width, 11.0, shade));
        shapes.push(label(
            (94.0 + width, y + 10.0),
            &point.said,
            9.0,
            Anchor::Start,
        ));
        y += 17.0;
    }
    Drawing { height: y, shapes }
}

/// The places along the width of points standing up, with their names under and values over.
fn standing(points: &[Point], top: f64, line: bool) -> Drawing {
    let most = largest(points);
    let step = WIDTH / points.len() as f64;
    let base = top + 112.0;
    let mut shapes = Vec::new();
    let mut joined = Vec::new();
    for (at, point) in points.iter().enumerate() {
        let x = step * (at as f64 + 0.5);
        let height = 96.0 * point.value / most;
        if line {
            joined.push((x, base - height));
        } else {
            let width = (step * 0.6).min(44.0);
            let shade = usize::from(point.value < most);
            shapes.push(area(x - width / 2.0, base - height, width, height, shade));
        }
        shapes.push(label(
            (x, base - height - 4.0),
            &point.said,
            8.0,
            Anchor::Middle,
        ));
        shapes.push(label((x, base + 11.0), &point.name, 8.0, Anchor::Middle));
    }
    shapes.push(Shape::Stroke(vec![(0.0, base), (WIDTH, base)]));
    if line {
        shapes.push(Shape::Stroke(joined));
    }
    Drawing {
        height: base + 16.0,
        shapes,
    }
}

/// A piece of a ring from `from` to `to`, in turns from the top.
fn slice(centre: (f64, f64), from: f64, to: f64, shade: usize) -> Shape {
    let steps = ((to - from) * 72.0).ceil().max(1.0) as usize;
    let at = |turn: f64, radius: f64| {
        let angle = turn * std::f64::consts::TAU;
        (
            centre.0 + radius * angle.sin(),
            centre.1 - radius * angle.cos(),
        )
    };
    let turn = |step: usize| from + (to - from) * step as f64 / steps as f64;
    let outer = (0..=steps).map(|step| at(turn(step), 52.0));
    let inner = (0..=steps).rev().map(|step| at(turn(step), 30.0));
    Shape::Area {
        points: outer.chain(inner).collect(),
        shade,
    }
}

/// A ring with its parts named beside it.
fn ring(points: &[Point], top: f64) -> Drawing {
    let total: f64 = points.iter().map(|point| point.value).sum();
    let mut shapes = Vec::new();
    let mut from = 0.0;
    for (at, point) in points.iter().enumerate() {
        let shade = at % SHADES.len();
        let to = from + point.value / total.max(f64::MIN_POSITIVE);
        shapes.push(slice((56.0, top + 56.0), from, to, shade));
        from = to;
        let y = top + 12.0 + 15.0 * at as f64;
        shapes.push(area(124.0, y - 8.0, 8.0, 8.0, shade));
        let words = format!("{} · {}", point.name, point.said);
        shapes.push(label((138.0, y), &words, 9.0, Anchor::Start));
    }
    Drawing {
        height: top + 116.0_f64.max(18.0 + 15.0 * points.len() as f64),
        shapes,
    }
}

fn figure(text: &str) -> Option<Drawing> {
    let value = field(text, "valor").filter(|value| !value.is_empty())?;
    let mut shapes = vec![label((0.0, 28.0), value, 28.0, Anchor::Start)];
    let words = field(text, "texto").unwrap_or_default();
    shapes.push(label((0.0, 44.0), words, 10.0, Anchor::Start));
    Some(Drawing {
        height: 50.0,
        shapes,
    })
}

/// The drawing of a fence, or nothing when it cannot be drawn.
pub(super) fn drawing(text: &str) -> Option<Drawing> {
    let kind = field(text, "tipo")?;
    if kind == "cifra" {
        return figure(text);
    }
    let points = points(text)?;
    let title = field(text, "titulo").filter(|title| !title.is_empty());
    let top = if title.is_some() { 18.0 } else { 0.0 };
    let mut drawing = match kind {
        "barras" => standing(&points, top + 12.0, false),
        "lineas" => standing(&points, top + 12.0, true),
        "horizontal" => lying(&points, top),
        "anillo" => ring(&points, top),
        _ => return None,
    };
    if let Some(title) = title {
        drawing
            .shapes
            .push(label((0.0, 11.0), title, 11.0, Anchor::Start));
    }
    Some(drawing)
}

fn colour((r, g, b): (f64, f64, f64)) -> String {
    let byte = |value: f64| (value * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

fn path(points: &[(f64, f64)]) -> String {
    points
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The drawing as an SVG that sits in the page.
pub(super) fn svg(drawing: &Drawing, escape: impl Fn(&str) -> String) -> String {
    let height = drawing.height;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {height:.0}\" style=\"width:100%;max-width:36em;display:block;margin:1em 0\" role=\"img\" font-family=\"serif\">\n"
    );
    for shape in &drawing.shapes {
        match shape {
            Shape::Area { points, shade } => svg.push_str(&format!(
                "<polygon points=\"{}\" fill=\"{}\"/>\n",
                path(points),
                colour(SHADES[*shade])
            )),
            Shape::Stroke(points) => svg.push_str(&format!(
                "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\"/>\n",
                path(points),
                colour(SHADES[0])
            )),
            Shape::Label {
                at,
                text,
                size,
                anchor,
            } => {
                let anchor = match anchor {
                    Anchor::Start => "start",
                    Anchor::Middle => "middle",
                    Anchor::End => "end",
                };
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{size}\" text-anchor=\"{anchor}\">{}</text>\n",
                    at.0,
                    at.1,
                    escape(text)
                ));
            }
        }
    }
    svg.push_str("</svg>\n");
    svg
}
