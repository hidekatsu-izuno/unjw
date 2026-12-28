// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDocComments/DanglingDocCommentsEnum.java
class Compile85ff7ba23f9dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDocComments");
        fixture("DanglingDocCommentsEnum.java",
                "\n\n\n\n\n\n\n// This is a test of duplicate and misplaced doc comments in an enum class, using traditional comments\n\n/** Bad/Extra Enum Comment. */\n/** Good Enum Comment. */\n@Deprecated\n/** Misplaced: after anno. */\npublic /** Misplaced: after mods. */ enum DanglingDocCommentsEnum /** Misplaced: after ident */\n{\n    /** Bad/Extra enum-member Comment. */\n    /**\n     * Good enum-member Comment.\n     */\n    E1;\n\n    /** Bad/Extra Field Comment. */\n    /**\n     * Good Field Comment.\n     */\n    public int i;\n\n    /** Bad/Extra Method Comment. */\n    /**\n     * Good Method Comment.\n     */\n    public void m1() {\n    }\n\n    @SuppressWarnings(\"dangling-doc-comments\")\n    /** Bad/misplaced/suppressed comment. */\n    public void m2() {\n    }\n}");
        fixture("empty.out",
                "");
        fixture("DanglingDocCommentsEnum.enabled.out",
                "DanglingDocCommentsEnum.java:10:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:13:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:14:8: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:14:67: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:16:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:22:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsEnum.java:28:5: compiler.warn.dangling.doc.comment\n7 warnings\n");
        checkCompile(false, null, "-Xlint:dangling-doc-comments", "DanglingDocCommentsEnum.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "DanglingDocCommentsEnum.java");
        checkCompile(false, "DanglingDocCommentsEnum.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "DanglingDocCommentsEnum.java");
    }
}
