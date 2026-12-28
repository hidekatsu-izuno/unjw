// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDocComments/DanglingDocCommentsClass_Mixed.java
class Compile91fc8ed11776Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDocComments");
        fixture("DanglingDocCommentsClass_Mixed.java",
                "\n\n\n\n\n\n\n\n// This is a test of duplicate doc comments in a class, using a mixture of traditional and end-of-line comments\n// It is a useful test case for a real-world scenario in which an end-of-line comment is\n// placed between a traditional doc comment and its declaration.\n\n/** First Class Comment. */\n/// Second Class Comment.\n@Deprecated public class DanglingDocCommentsClass_Mixed\n    {\n    /** First Field Comment. */\n    /// Second Field Comment.\n    public int i;\n\n    /** First Method Comment. */\n    /// Second Method Comment.\n    public void m1() { }\n}");
        fixture("empty.out",
                "");
        fixture("DanglingDocCommentsClass_Mixed.enabled.out",
                "DanglingDocCommentsClass_Mixed.java:13:1: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Mixed.java:17:5: compiler.warn.dangling.doc.comment\nDanglingDocCommentsClass_Mixed.java:21:5: compiler.warn.dangling.doc.comment\n3 warnings\n");
        checkCompile(false, null, "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Mixed.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "DanglingDocCommentsClass_Mixed.java");
        checkCompile(false, "DanglingDocCommentsClass_Mixed.enabled.out", "-XDrawDiagnostics", "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Mixed.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "--disable-line-doc-comments", "-Xlint:dangling-doc-comments", "DanglingDocCommentsClass_Mixed.java");
    }
}
