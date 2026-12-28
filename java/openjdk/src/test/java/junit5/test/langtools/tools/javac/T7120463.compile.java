// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T7120463.java
class Compile04b80ab10cffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T7120463.out",
                "T7120463.java:9:24: compiler.err.cant.resolve.location: kindname.variable, i, , , (compiler.misc.location: kindname.class, T7120463, null)\nT7120463.java:9:28: compiler.err.cant.resolve.location: kindname.variable, len, , , (compiler.misc.location: kindname.class, T7120463, null)\n2 errors\n");
        fixture("T7120463.java",
                "\n\n\n\n\n\n\nclass T7120463 {\n    void test() { that(i < len, \"oopmap\"); }\n    void that(int i, String s) { };\n}\n");
        checkCompile(true, "T7120463.out", "-XDrawDiagnostics", "T7120463.java");
    }
}
