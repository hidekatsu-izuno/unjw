// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719h.java
class Compile5359a719b294Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719h.out",
                "T6985719h.java:13:56: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719h.B, f, java.util.List<java.lang.String>, T6985719h.A\n1 error\n");
        fixture("T6985719h.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719h {\n    abstract class A<X> { abstract void f(List<X> ls); }\n    abstract class B extends A<String> { abstract void f(List<Integer> ls); }\n}\n");
        checkCompile(true, "T6985719h.out", "-XDrawDiagnostics", "T6985719h.java");
    }
}
