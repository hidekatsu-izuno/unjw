// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDocComments/DanglingDocCommentsClass_Line.java
class Compile688b306eab86Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDocComments");
        fixture("DanglingDocCommentsClass_Line.java",
                "\n\n\n\n\n\n\n\n// This is a test of duplicate and misplaced doc comments in a class, using end-of-line comments\n\n/// Bad/Extra Class Comment.\n\n/// Good Class Comment.\n@Deprecated\n/// Misplaced: after anno.\npublic\n    /// Misplaced: after mods.\n    class DanglingDocCommentsClass_Line\n        /// Misplaced: after ident\n    {\n    /// Bad/Extra Field Comment.\n\n    /// Good Field Comment.\n    public int i;\n\n    /// Bad/Extra Method Comment.\n\n    /// Good Method Comment.\n    public void m1() { }\n\n    @SuppressWarnings(\"dangling-doc-comments\")\n    /// Bad/misplaced/suppressed comment.\n    public void m2() { }\n\n    public void m3(boolean b) {\n        ///------------------\n        /// Box comment\n        ///------------------\n        if (b) return;\n    }\n\n    public void m4a() {\n        /// Not a doc comment.\n        System.out.println();\n        /// Not a doc comment; not dangling for m4b\n    }\n\n    /// Good comment for m4b; no dangling comments.\n    public void m4b() { }\n\n    /// Comment ignored here: does not affect decls in block\n    static {\n        /// Good comment.\n        int i = 0;\n    }\n}");
        fixture("empty.out",
                "");
        fixture("DanglingDocCommentsClass_Line.enabled.out",
                "DanglingDocCommentsClass_Line.java:11:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Line.java:15:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Line.java:17:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Line.java:19:9: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Line.java:21:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Line.java:26:5: compiler.warn.dangling.doc.comment\n6 warnings\n");
        checkCompile(false, null, "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Line.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "DanglingDocCommentsClass_Line.java");
        checkCompile(false, "DanglingDocCommentsClass_Line.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Line.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "--disable-line-doc-comments", "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Line.java");
    }
}
