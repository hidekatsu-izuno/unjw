// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719b.java
class Compilefed498331a3bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719b.out",
                "T6985719b.java:14:14: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719b.B, f, java.util.List<java.lang.String>, T6985719b.A\n1 error\n");
        fixture("T6985719b.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719b {\n    abstract class A { abstract void f(List<String> ls); }\n    interface B { void f(List<Integer> ls); }\n    abstract class C extends A implements B {}\n}\n");
        checkCompile(true, "T6985719b.out", "-XDrawDiagnostics", "T6985719b.java");
    }
}
