//! Segmented ICC curves. Each interior sample table inherits its first
//! value from the preceding segment at the shared breakpoint.
use super::{number, word};

pub(super) struct Curve(Vec<Segment>);

struct Segment {
    end: f64,
    function: Function,
}

enum Function {
    Power([f64; 4]),
    Log([f64; 5]),
    Exp([f64; 5]),
    Samples { start: f64, values: Box<[f32]> },
}

impl Segment {
    fn eval(&self, x: f64) -> f64 {
        match &self.function {
            Function::Power([g, a, b, c]) => {
                let v = a * x + b;
                if *g == 1. {
                    v + c
                } else {
                    v.max(0.).powf(*g) + c
                }
            }
            Function::Log([g, a, b, c, d]) => {
                let v = b * x.powf(*g) + c;
                if v > 0. { a * v.log10() + d } else { *d }
            }
            Function::Exp([a, b, c, d, e]) => a * b.powf(c * x + d) + e,
            Function::Samples { start, values } => {
                let pos = (x - start) / (self.end - start) * (values.len() - 1) as f64;
                let i = (pos as usize).min(values.len() - 2);
                let a = f64::from(values[i]);
                a + (pos - i as f64) * (f64::from(values[i + 1]) - a)
            }
        }
    }
}

fn half(bytes: &[u8]) -> Option<usize> {
    Some(usize::from(u16::from_be_bytes(*bytes.first_chunk()?)))
}

fn params<const N: usize>(data: &mut &[u8]) -> Option<[f64; N]> {
    let mut result = [0.; N];
    for v in &mut result {
        *v = f64::from(number(data)?);
        *data = &data[4..];
    }
    Some(result)
}

impl Curve {
    pub(super) fn eval(&self, v: f64) -> f64 {
        let index = self.0.partition_point(|segment| v > segment.end);
        self.0[index].eval(v)
    }

    fn read(data: &[u8], budget: &mut usize) -> Option<Self> {
        if !data.starts_with(b"curf") {
            return None;
        }
        let count = half(data.get(8..)?)?;
        let first = 12 + 4 * count.checked_sub(1)?;
        let mut bytes = data.get(first..)?;
        *budget = budget.checked_sub(count * std::mem::size_of::<Segment>())?;
        let mut segments: Vec<Segment> = Vec::with_capacity(count);
        let mut start = f64::NEG_INFINITY;
        for i in 0..count {
            let end = if i + 1 == count {
                f64::INFINITY
            } else {
                f64::from(number(&data[12 + i * 4..])?)
            };
            if end <= start {
                return None;
            }
            let head = bytes.get(..12)?;
            bytes = &bytes[12..];
            let function = match &head[..4] {
                b"parf" => match half(&head[8..])? {
                    0 => Function::Power(params(&mut bytes)?),
                    1 => Function::Log(params(&mut bytes)?),
                    2 => Function::Exp(params(&mut bytes)?),
                    _ => return None,
                },
                b"samf" if i > 0 && i + 1 < count => {
                    let n = word(head, 8)?;
                    if n == 0 || n > bytes.len() / 4 {
                        return None;
                    }
                    *budget = budget.checked_sub((n + 1) * 4)?;
                    let mut values = Vec::with_capacity(n + 1);
                    values.push(segments.last()?.eval(start) as f32);
                    for sample in bytes[..n * 4].chunks_exact(4) {
                        values.push(number(sample)?);
                    }
                    bytes = &bytes[n * 4..];
                    Function::Samples {
                        start,
                        values: values.into_boxed_slice(),
                    }
                }
                _ => return None,
            };
            segments.push(Segment { end, function });
            start = end;
        }
        Some(Self(segments))
    }
}

pub(super) fn read<const N: usize>(data: &[u8], budget: &mut usize) -> Option<[Curve; N]> {
    let mut channel = |i| {
        let offset = word(data, i)?;
        let length = word(data, i + 4)?;
        if offset < 12 + 8 * N || offset % 4 != 0 {
            return None;
        }
        let tail = data.get(offset..)?;
        Curve::read(&tail[..length.min(tail.len())], budget)
    };
    (0..N)
        .map(|i| channel(12 + 8 * i))
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}
