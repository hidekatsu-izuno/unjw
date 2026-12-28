// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719a.java
class Compiled61c6437f069Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719a.out",
                "T6985719a.java:14:5: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719a.B, f, java.util.List<java.lang.String>, T6985719a.A\n1 error\n");
        fixture("T6985719a.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719a {\n    interface A { void f(List<String> ls); }\n    interface B { void f(List<Integer> ls); }\n    interface C extends A,B {}\n}\n");
        checkCompile(true, "T6985719a.out", "-XDrawDiagnostics", "T6985719a.java");
    }
}
