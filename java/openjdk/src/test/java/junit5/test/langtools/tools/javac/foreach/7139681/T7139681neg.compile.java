// OpenJDK 25 compiler fixture: test/langtools/tools/javac/foreach/7139681/T7139681neg.java
class Compile7e744a18557aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/foreach/7139681");
        fixture("T7139681neg.out",
                "T7139681neg.java:10:22: compiler.err.cant.resolve.location: kindname.variable, a, , , (compiler.misc.location: kindname.class, T7139681neg, null)\nT7139681neg.java:14:26: compiler.err.cant.resolve.location: kindname.variable, b, , , (compiler.misc.location: kindname.class, T7139681neg, null)\n2 errors\n");
        fixture("T7139681neg.java",
                "\n\n\n\n\n\n\nclass T7139681neg {\n    void testArray() {\n        for (int a : a) { }\n    }\n\n    void testIterable() {\n        for (Integer b : b) { }\n    }\n}\n");
        checkCompile(true, "T7139681neg.out", "-XDrawDiagnostics", "T7139681neg.java");
    }
}
