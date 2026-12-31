use super::*;
pub(crate) const FILTER: &str = "javax/swing/filechooser/FileFilter";
pub(crate) const EXTENSIONS: &str = "javax/swing/filechooser/FileNameExtensionFilter";
pub(crate) const VIEW: &str = "javax/swing/filechooser/FileView";
pub(crate) const EXT_ARRAY: &str = "[Ljava/lang/String;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(name, FILTER | EXTENSIONS | VIEW | ROOT | SYSTEM | UNIX)
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    if !binding(name) {
        return false;
    }
    if matches!(name, ROOT | SYSTEM | UNIX) {
        system(f, name);
        return true;
    }
    let native = PUBLIC | NATIVE;
    if name == EXTENSIONS {
        f.super_class = Some(FILTER.into());
        f.access |= FINAL;
        f.declare_field(PRIVATE | FINAL, "description", "Ljava/lang/String;");
        f.declare_field(PRIVATE | FINAL, "extensions", EXT_ARRAY);
        f.declare_method(
            native | VARARGS,
            "<init>",
            "(Ljava/lang/String;[Ljava/lang/String;)V",
        );
        f.declare_method(native, "getExtensions", "()[Ljava/lang/String;");
        f.declare_method(native, "toString", "()Ljava/lang/String;");
    } else {
        f.access |= ABSTRACT;
        f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
    }
    if name == VIEW {
        for (key, ty) in [
            ("getName", "java/lang/String"),
            ("getDescription", "java/lang/String"),
            ("getTypeDescription", "java/lang/String"),
            ("getIcon", "javax/swing/Icon"),
            ("isTraversable", "java/lang/Boolean"),
        ] {
            f.declare_method(native, key, &format!("(Ljava/io/File;)L{ty};"));
        }
    } else {
        let access = if name == FILTER {
            PUBLIC | ABSTRACT
        } else {
            native
        };
        f.declare_method(access, "accept", "(Ljava/io/File;)Z");
        f.declare_method(access, "getDescription", "()Ljava/lang/String;");
    }
    true
}

pub(crate) const SYSTEM: &str = "javax/swing/filechooser/FileSystemView";
pub(crate) const UNIX: &str = "javax/swing/filechooser/UnixFileSystemView";
pub(crate) const ROOT: &str = "javax/swing/filechooser/FileSystemView$FileSystemRoot";
pub(crate) const FILE: &str = "java/io/File";
pub(crate) const FILES: &str = "[Ljava/io/File;";
pub(crate) const FS_TYPE: &str = "Ljavax/swing/filechooser/FileSystemView;";
pub(crate) const MAKE_FILE: &str = "(Ljava/io/File;Ljava/lang/String;)Ljava/io/File;";
pub(crate) const FROM_PATH: &str = "(Ljava/lang/String;)Ljava/io/File;";
pub(crate) const FILE_MAP: &str = "(Ljava/io/File;)Ljava/io/File;";
pub(crate) const FILE_TEST: &str = "(Ljava/io/File;)Z";
pub(crate) const GET_FILES: &str = "()[Ljava/io/File;";
fn system(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == ROOT {
        f.access &= !PUBLIC;
        f.super_class = Some(FILE.into());
        for desc in ["(Ljava/io/File;)V", "(Ljava/lang/String;)V"] {
            f.declare_method(a, "<init>", desc);
        }
        f.declare_method(a, "isDirectory", "()Z");
        f.declare_method(a, "getName", "()Ljava/lang/String;");
        return;
    }
    if name == UNIX {
        f.access &= !PUBLIC;
        f.super_class = Some(SYSTEM.into());
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(a, "createNewFolder", FILE_MAP);
        for key in [
            "isFileSystemRoot",
            "isDrive",
            "isFloppyDrive",
            "isComputerNode",
        ] {
            f.declare_method(a, key, FILE_TEST);
        }
        return;
    }
    f.access |= ABSTRACT;
    f.declare_field(STATIC, "unixFileSystemView", FS_TYPE);
    f.declare_method(
        a | STATIC,
        "getFileSystemView",
        "()Ljavax/swing/filechooser/FileSystemView;",
    );
    f.declare_method(a, "<init>", "()V");
    for key in [
        "isRoot",
        "isFileSystem",
        "isHiddenFile",
        "isFileSystemRoot",
        "isDrive",
        "isFloppyDrive",
        "isComputerNode",
        "isLink",
    ] {
        f.declare_method(a, key, FILE_TEST);
    }
    for key in ["getSystemDisplayName", "getSystemTypeDescription"] {
        f.declare_method(a, key, "(Ljava/io/File;)Ljava/lang/String;");
    }
    for key in ["getDefaultDirectory", "getHomeDirectory"] {
        f.declare_method(a, key, "()Ljava/io/File;");
    }
    for key in ["getChild", "createFileObject"] {
        f.declare_method(a, key, MAKE_FILE);
    }
    for key in ["getParentDirectory", "getLinkLocation"] {
        f.declare_method(a, key, FILE_MAP);
    }
    f.declare_method(a, "getSystemIcon", "(Ljava/io/File;)Ljavax/swing/Icon;");
    f.declare_method(a, "getSystemIcon", "(Ljava/io/File;II)Ljavax/swing/Icon;");
    f.declare_method(a, "createFileObject", FROM_PATH);
    f.declare_method(a, "isParent", "(Ljava/io/File;Ljava/io/File;)Z");
    f.declare_method(a, "isTraversable", "(Ljava/io/File;)Ljava/lang/Boolean;");
    f.declare_method(a, "getFiles", "(Ljava/io/File;Z)[Ljava/io/File;");
    f.declare_method(a, "getRoots", GET_FILES);
    f.declare_method(a, "getChooserComboBoxFiles", GET_FILES);
    f.declare_method(a | FINAL, "getChooserShortcutPanelFiles", GET_FILES);
    f.declare_method(PUBLIC | ABSTRACT, "createNewFolder", FILE_MAP);
    f.declare_method(PROTECTED | NATIVE, "createFileSystemRoot", FILE_MAP);
}
