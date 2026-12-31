use super::*;
pub struct OptionPanePainter;
pub struct FileChooserPainter;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageIcon {
    Error,
    Information,
    Question,
    Warning,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileChooserIcon {
    File,
    Directory,
    UpFolder,
    NewFolder,
    HardDrive,
    FloppyDrive,
    HomeFolder,
    DetailsView,
    ListView,
}
impl OptionPanePainter {
    pub fn icon(c: &mut Canvas<'_>, icon: MessageIcon) {
        let mut a = Artwork::new(c, "OptionPane");
        match icon {
            MessageIcon::Error => {
                a.fill(Path(1), Color(1));
                a.fill(Path(2), Gradient(1));
                a.fill(Path(3), Color(6));
                a.fill(Oval(1), Color(6));
                a.fill(Path(4), Color(7))
            }
            MessageIcon::Information => {
                for _ in 0..3 {
                    a.fill(Oval(2), Color(8))
                }
                for i in 3..=5 {
                    a.fill(Oval(i), Gradient(i - 1))
                }
                a.fill(Path(5), Color(6));
                a.fill(Oval(6), Color(6))
            }
            MessageIcon::Question => {
                for i in 3..=5 {
                    a.fill(Oval(i), Gradient(i + 2))
                }
                a.fill(Path(6), Color(27));
                a.fill(Oval(1), Color(27))
            }
            MessageIcon::Warning => {
                a.fill(Rect(1), Color(8));
                for i in 7..=9 {
                    a.fill(Path(i), Gradient(i + 1))
                }
                a.fill(Oval(7), Color(37))
            }
        }
    }
}
impl FileChooserPainter {
    pub fn background(c: &mut Canvas<'_>) {
        Artwork::new(c, "FileChooser").fill(Rect(1), Color(1))
    }
    pub fn icon(c: &mut Canvas<'_>, icon: FileChooserIcon) {
        use FileChooserIcon::*;
        let mut a = Artwork::new(c, "FileChooser");
        match icon {
            File => {
                a.fill(Path(1), Color(2));
                a.fill(Rect(2), Color(3));
                a.fill(Path(2), Gradient(1));
                a.fill(Path(3), Gradient(2));
                a.fill(Path(4), Color(8));
                a.fill(Path(5), Color(9))
            }
            Directory | NewFolder => {
                a.fill(Path(6), Color(10));
                a.fill(Path(7), Gradient(3));
                a.fill(Path(8), Gradient(4));
                for i in 3..=5 {
                    a.fill(Rect(i), Color(i + 13))
                }
                a.fill(Path(9), Gradient(5));
                a.fill(Path(10), Gradient(6));
                a.fill(Path(11), Color(24));
                if icon == NewFolder {
                    a.fill(Path(20), Color(38));
                    a.fill(Path(21), Color(39));
                    a.fill(Path(22), Radial(1))
                }
            }
            UpFolder => {
                for i in 12..=15 {
                    a.fill(Path(i), Gradient(i - 5))
                }
                a.fill(Path(16), Color(32));
                a.fill(Path(17), Gradient(11));
                a.fill(Path(18), Color(35));
                a.fill(Path(19), Gradient(12))
            }
            HardDrive => {
                a.fill(Rect(6), Color(43));
                a.fill(Rect(7), Color(44));
                a.fill(Rect(8), Gradient(13));
                a.fill(Path(23), Gradient(14));
                a.fill(Rect(9), Color(49));
                a.fill(Rect(10), Color(49));
                a.fill(Oval(1), Color(50));
                a.fill(Path(24), Gradient(15));
                for (i, color) in [53, 53, 54, 55, 55, 55].into_iter().enumerate() {
                    a.fill(Oval(i + 2), Color(color))
                }
                for i in 11..=13 {
                    a.fill(Rect(i), Color(56))
                }
            }
            FloppyDrive => {
                for i in 25..=28 {
                    a.fill(Path(i), Gradient(i - 9))
                }
                a.fill(Path(29), Color(69));
                for (i, color) in [70, 40, 67, 71, 44].into_iter().enumerate() {
                    a.fill(Rect(i + 14), Color(color))
                }
            }
            HomeFolder => {
                a.fill(Path(30), Color(72));
                a.fill(Path(31), Color(73));
                a.fill(Rect(19), Gradient(20));
                a.fill(Rect(20), Color(76));
                a.fill(Path(32), Gradient(21));
                a.fill(Rect(21), Gradient(22));
                a.fill(Path(33), Gradient(23));
                a.fill(Path(34), Color(83));
                a.fill(Path(35), Gradient(24));
                a.fill(Path(36), Gradient(25))
            }
            DetailsView => {
                a.fill(Rect(22), Gradient(26));
                a.fill(Rect(23), Gradient(27));
                for i in [24, 5, 25] {
                    a.fill(Rect(i), Color(93))
                }
                a.fill(Rect(26), Color(94));
                a.fill(Oval(8), Gradient(28));
                a.fill(Oval(9), Radial(2));
                a.fill(Path(37), Gradient(29));
                a.fill(Path(38), Gradient(30));
                for i in 27..=30 {
                    a.fill(Rect(i), Color(i + 77))
                }
            }
            ListView => {
                a.fill(Rect(31), Gradient(26));
                a.fill(Rect(32), Gradient(31));
                a.fill(Rect(33), Color(109));
                a.fill(Rect(34), Gradient(32));
                for i in 35..=37 {
                    a.fill(Rect(i), Color(i + 76))
                }
                a.fill(Rect(38), Gradient(33));
                a.fill(Rect(39), Color(116));
                a.fill(Rect(40), Gradient(34));
                a.fill(Rect(41), Gradient(35));
                a.fill(Rect(42), Color(119));
                for i in 43..=52 {
                    a.fill(
                        Rect(i),
                        Color(if matches!(i, 46 | 48 | 49 | 51 | 52) {
                            122
                        } else {
                            121
                        }),
                    )
                }
            }
        }
    }
}
