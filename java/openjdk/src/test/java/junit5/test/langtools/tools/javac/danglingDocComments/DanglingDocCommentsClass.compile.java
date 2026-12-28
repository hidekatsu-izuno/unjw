// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDocComments/DanglingDocCommentsClass.java
class Compileb238ab6cb580Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDocComments");
        fixture("DanglingDocCommentsClass.java",
                "\n\n\n\n\n\n\n// This is a test of duplicate and misplaced doc comments in a class, using traditional comments\n\n/** Bad/Extra Class Comment. */\n/** Good Class Comment. */\n@Deprecated\n/** Misplaced: after anno. */\npublic /** Misplaced: after mods. */ class DanglingDocCommentsClass /** Misplaced: after ident */ {\n    /** Bad/Extra Field Comment. */\n    /** Good Field Comment. */\n    public int i;\n\n    /** Bad/Extra Method Comment. */\n    /** Good Method Comment. */\n    public void m1() { }\n\n    @SuppressWarnings(\"dangling-doc-comments\")\n    /** Bad/misplaced/suppressed comment. */\n    public void m2() { }\n\n    public void m3(boolean b) {\n        /****************\n         * Box comment  *\n         ***************/\n        if (b) return;\n    }\n\n    public void m4a() {\n        /** Not a doc comment. */\n        System.out.println();\n        /** Not a doc comment; not dangling for m4b */\n    }\n\n    /** Good comment for m4b; no dangling comments. */\n    public void m4b() { }\n\n    /** Comment ignored here: does not affect decls in block */\n    static {\n        /** Good comment. */\n        int i = 0;\n    }\n}");
        fixture("empty.out",
                "");
        fixture("DanglingDocCommentsClass.enabled.out",
                "DanglingDocCommentsClass.java:10:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass.java:13:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass.java:14:8: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass.java:14:69: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass.java:15:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass.java:19:5: compiler.warn.dangling.doc.comment\n6 warnings\n");
        checkCompile(false, null, "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "DanglingDocCommentsClass.java");
        checkCompile(false, "DanglingDocCommentsClass.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass.java");
    }
}
