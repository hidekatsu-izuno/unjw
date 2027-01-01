//! Keep selected rows in model coordinates while a RowSorter changes its
//! mapping. A filter can temporarily hide any of the selected rows.
use super::selection::Rows;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub anchor: i32,
    pub lead: i32,
    pub rows: Vec<i32>,
}
impl Selection {
    pub fn map<E>(&self, mut convert: impl FnMut(i32) -> Result<i32, E>) -> Result<Self, E> {
        let mut index = |i| if i < 0 { Ok(-1) } else { convert(i) };
        let anchor = index(self.anchor)?;
        let lead = index(self.lead)?;
        let mut rows = Vec::with_capacity(self.rows.len());
        for &i in &self.rows {
            let j = index(i)?;
            if j >= 0 {
                rows.push(j);
            }
        }
        Ok(Self { anchor, lead, rows })
    }
    pub fn adjust(&self, change: &Rows) -> Self {
        self.map::<std::convert::Infallible>(|i| {
            Ok(match *change {
                Rows::Structure | Rows::All => -1,
                Rows::Insert(start, n) if i >= start => i.wrapping_add(n),
                Rows::Delete(start, end) if i >= start => {
                    if i <= end {
                        -1
                    } else {
                        i.wrapping_sub(end.wrapping_sub(start).wrapping_add(1))
                    }
                }
                _ => i,
            })
        })
        .unwrap()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deleted_and_filtered_rows_are_distinct() {
        let selected = Selection {
            anchor: 1,
            lead: 4,
            rows: vec![1, 3, 4],
        };
        let model = selected.adjust(&Rows::Delete(2, 3));
        assert_eq!(
            model,
            Selection {
                anchor: 1,
                lead: 2,
                rows: vec![1, 2]
            }
        );
        let hidden = model
            .map::<()>(|i| Ok(if i == 1 { -1 } else { i - 1 }))
            .unwrap();
        assert_eq!(
            hidden,
            Selection {
                anchor: -1,
                lead: 1,
                rows: vec![1]
            }
        );
        assert_eq!(model.adjust(&Rows::Insert(2, 2)).rows, [1, 4]);
    }
}
