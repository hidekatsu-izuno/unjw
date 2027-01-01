pub mod glob;
// BasicFileChooserUI approval rules, with file status supplied by the
// application's File and FileSystemView.
pub const CANCEL: i32 = 0;
pub const APPROVE: i32 = 1;
pub const ENTER: i32 = 2;

pub fn approve(mode: i32, directory: i32, traversable: i32, shortcut: i32, exists: i32) -> i32 {
    let allow_dirs = matches!(mode, 1 | 2);
    let allow_files = matches!(mode, 0 | 2);
    if directory != 0 {
        if traversable != 0 && (shortcut != 0 || !allow_dirs) {
            ENTER
        } else if allow_dirs {
            APPROVE
        } else {
            CANCEL
        }
    } else if allow_files || (allow_dirs && exists == 0) {
        // A path that does not exist yet may be a new directory.
        APPROVE
    } else {
        CANCEL
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn respects_mode_and_directory_navigation() {
        assert_eq!(approve(0, 1, 1, 0, 1), ENTER);
        assert_eq!(approve(0, 1, 0, 0, 1), CANCEL);
        assert_eq!(approve(1, 1, 1, 0, 1), APPROVE);
        assert_eq!(approve(1, 0, 0, 0, 1), CANCEL);
        assert_eq!(approve(1, 0, 0, 0, 0), APPROVE);
        assert_eq!(approve(2, 1, 1, 1, 1), ENTER);
        assert_eq!(approve(2, 1, 1, 0, 1), APPROVE);
    }
}
