//! Text formats shared by basic look-and-feel transfer handlers.
pub const FLAVORS: [&str; 8] = [
    "text/html;class=java.lang.String",
    "text/html;class=java.io.Reader",
    "text/html;charset=unicode;class=java.io.InputStream",
    "text/plain;class=java.lang.String",
    "text/plain;class=java.io.Reader",
    "text/plain;charset=unicode;class=java.io.InputStream",
    "application/x-java-jvm-local-objectref;class=java.lang.String",
    "application/x-java-serialized-object;class=java.lang.String",
];

pub enum Axis {
    All(i32),
    Selected(Vec<i32>),
}
impl Axis {
    fn len(&self) -> usize {
        match self {
            Self::All(n) => (*n).max(0) as usize,
            Self::Selected(indices) => indices.len(),
        }
    }
    fn index(&self, i: usize) -> i32 {
        match self {
            Self::All(_) => i as i32,
            Self::Selected(indices) => indices[i],
        }
    }
}

#[derive(Debug, Default)]
pub struct Text {
    pub plain: Vec<u16>,
    pub html: Vec<u16>,
}
impl Text {
    /// JTable reads selected cells once in view order. Copy the UTF-16 units
    /// directly so text containing unpaired surrogates survives a transfer.
    pub fn table<E>(
        rows: Axis,
        columns: Axis,
        mut value: impl FnMut(i32, i32) -> Result<Vec<u16>, E>,
    ) -> Result<Option<Self>, E> {
        if rows.len() == 0
            || columns.len() == 0
            || matches!((&rows, &columns), (Axis::All(_), Axis::All(_)))
        {
            return Ok(None);
        }
        let mut output = Self::default();
        output
            .html
            .extend("<html>\n<body>\n<table>\n".encode_utf16());
        for r in 0..rows.len() {
            if r > 0 {
                output.plain.push(b'\n' as u16);
            }
            output.html.extend("<tr>\n".encode_utf16());
            for col in 0..columns.len() {
                if col > 0 {
                    output.plain.push(b'\t' as u16);
                }
                let text = value(rows.index(r), columns.index(col))?;
                output.plain.extend_from_slice(&text);
                output.html.extend("  <td>".encode_utf16());
                output.html.extend_from_slice(&text);
                output.html.extend("</td>\n".encode_utf16());
            }
            output.html.extend("</tr>\n".encode_utf16());
        }
        output
            .html
            .extend("</table>\n</body>\n</html>".encode_utf16());
        Ok(Some(output))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_cells() {
        let output = Text::table(
            Axis::Selected(vec![0, 4]),
            Axis::Selected(vec![1, 3]),
            |r, c| Ok::<_, ()>(vec![48 + r as u16, 48 + c as u16]),
        )
        .unwrap()
        .unwrap();
        assert_eq!(String::from_utf16(&output.plain).unwrap(), "01\t03\n41\t43");
        assert!(
            String::from_utf16(&output.html)
                .unwrap()
                .ends_with("  <td>43</td>\n</tr>\n</table>\n</body>\n</html>")
        );
    }
    #[test]
    fn no_selection_does_not_read_model() {
        for rows in [Axis::All(5), Axis::Selected(vec![])] {
            assert!(
                Text::table::<()>(rows, Axis::All(3), |_, _| panic!())
                    .unwrap()
                    .is_none()
            );
        }
    }
}
