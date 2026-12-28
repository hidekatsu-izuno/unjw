// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6182950/T6182950a.java
class Compiledf78edcd564fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6182950");
        fixture("T6182950a.out",
                "T6182950a.java:12:12: compiler.err.name.clash.same.erasure: m(java.util.List<java.lang.Integer>), m(java.util.List<java.lang.String>)\n1 error\n");
        fixture("T6182950a.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6182950a {\n    int m(List<String> l) {return 0;}\n    double m(List<Integer> l) {return 0;}\n}\n");
        checkCompile(true, "T6182950a.out", "-XDrawDiagnostics", "T6182950a.java");
    }
}
