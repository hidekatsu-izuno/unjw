// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6182950/T6182950b.java
class Compile87873b975134Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6182950");
        fixture("T6182950b.out",
                "T6182950b.java:15:16: compiler.err.name.clash.same.erasure.no.override: m, java.util.List<java.lang.Integer>, T6182950b.B, m, java.util.List<java.lang.String>, T6182950b.A\n1 error\n");
        fixture("T6182950b.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6182950b {\n    static class A {\n        int m(List<String> l) {return 0;}\n    }\n    static class B extends A {\n        double m(List<Integer> l) {return 0;}\n    }\n}\n");
        checkCompile(true, "T6182950b.out", "-XDrawDiagnostics", "T6182950b.java");
    }
}
