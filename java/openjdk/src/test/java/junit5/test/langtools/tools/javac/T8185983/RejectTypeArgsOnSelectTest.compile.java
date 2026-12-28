// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8185983/RejectTypeArgsOnSelectTest.java
class Compile82bc25a5abeaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8185983");
        fixture("RejectTypeArgsOnSelectTest.out",
                "RejectTypeArgsOnSelectTest.java:11:104: compiler.err.illegal.start.of.expr\n1 error\n");
        fixture("RejectTypeArgsOnSelectTest.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass RejectTypeArgsOnSelectTest {\n    Iterator<RejectTypeArgsOnSelectTest> nullIter = Collections.<RejectTypeArgsOnSelectTest>EMPTY_LIST.iterator();\n}\n");
        checkCompile(true, "RejectTypeArgsOnSelectTest.out", "-XDrawDiagnostics", "RejectTypeArgsOnSelectTest.java");
    }
}
