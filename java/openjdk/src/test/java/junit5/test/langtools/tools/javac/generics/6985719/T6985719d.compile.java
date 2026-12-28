// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719d.java
class Compiled4cc4bbe63d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719d.out",
                "T6985719d.java:14:14: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719d.B, f, java.util.List<java.lang.String>, T6985719d.A\n1 error\n");
        fixture("T6985719d.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719d {\n    abstract class A { abstract void f(List<String> ls); }\n    interface B<X> { void f(List<X> ls); }\n    abstract class C extends A implements B<Integer> {}\n}\n");
        checkCompile(true, "T6985719d.out", "-XDrawDiagnostics", "T6985719d.java");
    }
}
