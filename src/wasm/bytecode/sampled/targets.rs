//! AudioSystem concatenates provider results in order, including duplicates.
use super::*;

// Both calls use local 1 for the source format, when present.
const SOURCE: u32 = 2;
const KIND: u32 = 3;
const BITS: u32 = 4;
const BUFFER: u32 = 5;
const COUNT: u32 = 6;
const MATCHED: u32 = 7;
const RESULT: u32 = 8;
const DEST: u32 = 9;
const SIGNED: i32 = 1;
const UNSIGNED: i32 = 2;
const FLOAT: i32 = 3;
const ALAW: i32 = 4;
const ULAW: i32 = 5;

fn eq(local: u32, value: i32, c: &mut Code) {
    c.extend([W::LocalGet(local), W::I32Const(value), W::I32Eq]);
}
fn begin(array: u32, c: &mut Code) {
    c.extend([W::LocalGet(BUFFER), cast(array), W::LocalGet(COUNT)]);
}
fn append(array: u32, c: &mut Code) {
    c.extend([
        W::ArraySet(array),
        W::LocalGet(COUNT),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(COUNT),
    ]);
}

pub(super) fn emit<T: Read + Seek>(
    n: &str,
    d: &str,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let formats = n == "getTargetFormats";
    let encoding_only = d.starts_with("(Ljavax/sound/sampled/AudioFormat$Encoding;)");
    let array = l.classes.load(d.split_once(')').unwrap().1)?;
    nonnull(0, l, c);
    if formats {
        nonnull(1, l, c);
        super::choose(ENC, &ENCODINGS, 0, l, c)?;
        c.push(W::LocalSet(DEST));
    } else if !encoding_only {
        c.extend([W::LocalGet(0), W::LocalSet(1)]);
    }
    if encoding_only {
        c.push(W::LocalGet(0));
    } else {
        c.extend([
            W::LocalGet(1),
            call(B(AudioFormat), "getSampleSizeInBits", "()I", l)?,
            W::LocalSet(BITS),
            W::LocalGet(1),
            call(
                B(AudioFormat),
                "getEncoding",
                "()Ljavax/sound/sampled/AudioFormat$Encoding;",
                l,
            )?,
        ]);
    }
    c.push(W::LocalSet(SOURCE));
    super::choose(ENC, &ENCODINGS, SOURCE, l, c)?;
    // At most nine entries for PCM_SIGNED across all four built-in providers.
    c.extend([
        W::LocalSet(KIND),
        W::I32Const(9),
        W::ArrayNewDefault(array),
        W::LocalSet(BUFFER),
    ]);
    if encoding_only {
        for (kind, targets) in [
            (
                SIGNED,
                &[
                    ULAW, SIGNED, SIGNED, UNSIGNED, SIGNED, UNSIGNED, FLOAT, ALAW, SIGNED,
                ][..],
            ),
            (UNSIGNED, &[SIGNED, UNSIGNED, SIGNED, UNSIGNED, FLOAT]),
            (FLOAT, &[SIGNED, UNSIGNED, FLOAT]),
            (ALAW, &[ALAW, SIGNED]),
            (ULAW, &[ULAW, SIGNED]),
        ] {
            eq(KIND, kind, c);
            c.push(W::If(E));
            for target in targets {
                begin(array, c);
                constant(ENC, ENCODINGS[*target as usize - 1], l, c);
                append(array, c);
            }
            c.push(W::End);
        }
        eq(KIND, 0, c);
    } else {
        let fmt = l.builtin_instance(B(AudioFormat));
        let output = Output {
            formats,
            fmt,
            array,
        };
        output.law(ULAW, l, c)?;
        output.pcm(l, c)?;
        // The floating-point converter needs a packed frame and valid sample width.
        eq(KIND, SIGNED, c);
        eq(KIND, UNSIGNED, c);
        c.push(W::I32Or);
        eq(KIND, FLOAT, c);
        eq(BITS, 32, c);
        eq(BITS, 64, c);
        c.extend([W::I32Or, W::I32And, W::I32Or]);
        field(fmt, 4, 1, c);
        c.extend([W::I32Eqz, W::I32Eqz, W::I32And]);
        field(fmt, 4, 1, c);
        field(fmt, 3, 1, c);
        c.extend([
            W::LocalGet(BITS),
            W::I32Const(7),
            W::I32Add,
            W::I32Const(8),
            W::I32DivS,
            W::I32Mul,
            W::I32Eq,
            W::I32And,
            W::If(E),
        ]);
        use Order::{Big, Little};
        output.offer(
            SIGNED,
            &[
                (8, Little),
                (16, Little),
                (16, Big),
                (24, Little),
                (24, Big),
            ],
            Layout::Wildcard,
            l,
            c,
        )?;
        output.offer(
            UNSIGNED,
            &[
                (8, Little),
                (16, Big),
                (16, Little),
                (24, Big),
                (24, Little),
            ],
            Layout::Wildcard,
            l,
            c,
        )?;
        output.offer(
            FLOAT,
            &[(32, Little), (32, Big), (64, Little), (64, Big)],
            Layout::Wildcard,
            l,
            c,
        )?;
        c.push(W::End);
        output.law(ALAW, l, c)?;
        c.extend([W::LocalGet(MATCHED), W::I32Eqz]);
        if formats {
            c.extend([
                W::LocalGet(0),
                W::LocalGet(SOURCE),
                call(B(ENC), "equals", EQ, l)?,
                W::I32And,
            ]);
        }
    }
    c.push(W::If(E));
    begin(array, c);
    c.push(W::LocalGet(if formats { 1 } else { SOURCE }));
    append(array, c);
    c.push(W::End);
    finish(array, c);
    let locals = [R, R, I, I, R, I, I, R, I];
    Ok(locals[usize::from(formats)..].to_vec())
}
fn finish(array: u32, c: &mut Code) {
    c.extend([
        W::LocalGet(COUNT),
        W::ArrayNewDefault(array),
        W::LocalTee(RESULT),
        cast(array),
        W::I32Const(0),
        W::LocalGet(BUFFER),
        cast(array),
        W::I32Const(0),
        W::LocalGet(COUNT),
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        },
        W::LocalGet(RESULT),
    ]);
}

// The provider receives the source format last. Use the same local slots
// and lossless conversion rules as the aggregate AudioSystem queries.
pub(super) fn pcm<T: Read + Seek>(
    n: &str,
    d: &str,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let formats = n == "getTargetFormats";
    let array = l.classes.load(d.split_once(')').unwrap().1)?;
    nonnull(1, l, c);
    if formats {
        nonnull(2, l, c);
        super::choose(ENC, &ENCODINGS, 1, l, c)?;
        c.extend([W::LocalSet(DEST), W::LocalGet(2), W::LocalSet(1)]);
    }
    c.extend([
        W::LocalGet(1),
        call(B(AudioFormat), "getSampleSizeInBits", "()I", l)?,
        W::LocalSet(BITS),
        W::LocalGet(1),
        call(B(AudioFormat), "getEncoding", "()Ljavax/sound/sampled/AudioFormat$Encoding;", l)?,
        W::LocalSet(SOURCE),
    ]);
    super::choose(ENC, &ENCODINGS[..2], SOURCE, l, c)?;
    c.extend([W::LocalSet(KIND), W::I32Const(3), W::ArrayNewDefault(array), W::LocalSet(BUFFER)]);
    let output = Output { formats, fmt: l.builtin_instance(B(AudioFormat)), array };
    output.pcm(l, c)?;
    finish(array, c);
    let locals = [R, I, I, R, I, I, R, I];
    Ok(locals[usize::from(formats)..].to_vec())
}

enum Layout {
    Preserve,
    Wildcard,
    Companded,
}
enum Order {
    Little,
    Big,
    Source,
    Opposite,
}
struct Output {
    formats: bool,
    fmt: u32,
    array: u32,
}
impl Output {
    fn pcm<T: Read + Seek>(&self, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
        for (source, other) in [(SIGNED, UNSIGNED), (UNSIGNED, SIGNED)] {
            eq(KIND, source, c);
            c.push(W::If(E));
            eq(BITS, 8, c);
            c.push(W::If(E));
            self.offer(other, &[(8, Order::Little)], Layout::Preserve, l, c)?;
            c.push(W::End);
            eq(BITS, 16, c);
            c.push(W::If(E));
            for target in [UNSIGNED, SIGNED] {
                let orders = &[(16, Order::Source), (16, Order::Opposite)];
                self.offer(
                    target,
                    &orders[usize::from(source == target)..],
                    Layout::Preserve,
                    l,
                    c,
                )?;
            }
            c.extend([W::End, W::End]);
        }
        Ok(())
    }

    fn law<T: Read + Seek>(&self, law: i32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
        eq(KIND, law, c);
        eq(BITS, 8, c);
        c.extend([W::I32And, W::If(E)]);
        self.offer(
            SIGNED,
            &[(16, Order::Little), (16, Order::Big)],
            Layout::Companded,
            l,
            c,
        )?;
        c.push(W::End);
        eq(KIND, SIGNED, c);
        eq(BITS, 16, c);
        c.extend([W::I32And, W::If(E)]);
        self.offer(law, &[(8, Order::Little)], Layout::Companded, l, c)?;
        c.push(W::End);
        Ok(())
    }
    fn offer<T: Read + Seek>(
        &self,
        kind: i32,
        specs: &[(i32, Order)],
        layout: Layout,
        l: &mut Linker<T>,
        c: &mut Code,
    ) -> Result<()> {
        let name = ENCODINGS[kind as usize - 1];
        if !self.formats {
            begin(self.array, c);
            constant(ENC, name, l, c);
            append(self.array, c);
            eq(KIND, kind, c);
            c.extend([W::LocalGet(MATCHED), W::I32Or, W::LocalSet(MATCHED)]);
            return Ok(());
        }
        eq(DEST, kind, c);
        c.push(W::If(E));
        for &(bits, ref order) in specs {
            begin(self.array, c);
            constant(ENC, name, l, c);
            let rate = |c: &mut Code| {
                if matches!(layout, Layout::Wildcard) {
                    c.push(W::F32Const((-1.0f32).into()))
                } else {
                    field(self.fmt, 1, 1, c)
                }
            };
            rate(c);
            c.push(W::I32Const(bits));
            field(self.fmt, 3, 1, c);
            // PCM sign and byte-order changes preserve padding and frame rate.
            if matches!(layout, Layout::Preserve) {
                field(self.fmt, 4, 1, c);
                field(self.fmt, 5, 1, c);
            } else {
                field(self.fmt, 3, 1, c);
                c.extend([W::I32Const(bits / 8), W::I32Mul]);
                rate(c);
            }
            match order {
                Order::Little => c.push(W::I32Const(0)),
                Order::Big => c.push(W::I32Const(1)),
                Order::Source => field(self.fmt, 6, 1, c),
                Order::Opposite => {
                    field(self.fmt, 6, 1, c);
                    c.push(W::I32Eqz);
                }
            }
            c.extend([NIL, W::StructNew(self.fmt), W::LocalTee(RESULT)]);
            append(self.array, c);
            c.extend([
                W::LocalGet(1),
                W::LocalGet(RESULT),
                call(B(AudioFormat), "matches", MATCH, l)?,
                W::LocalGet(MATCHED),
                W::I32Or,
                W::LocalSet(MATCHED),
            ]);
        }
        c.push(W::End);
        Ok(())
    }
}
