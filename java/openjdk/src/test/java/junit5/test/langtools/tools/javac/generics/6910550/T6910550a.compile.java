// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6910550/T6910550a.java
class Compile64d0cca9baf8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6910550");
        fixture("T6910550a.out",
                "T6910550a.java:13:10: compiler.err.name.clash.same.erasure: m(java.util.List<java.lang.Integer>), m(java.util.List<java.lang.String>)\n1 error\n");
        fixture("T6910550a.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6910550a {\n    void m(List<String> ls) {}\n    void m(List<Integer> li) {}\n\n    { m(Arrays.asList(12)); }\n}\n");
        checkCompile(true, "T6910550a.out", "-XDrawDiagnostics", "T6910550a.java");
    }
}
