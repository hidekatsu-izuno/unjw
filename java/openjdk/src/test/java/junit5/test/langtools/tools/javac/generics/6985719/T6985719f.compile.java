// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719f.java
class Compileace51bf4aad4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719f.out",
                "T6985719f.java:13:39: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719f.B, f, java.util.List<java.lang.String>, T6985719f.A\n1 error\n");
        fixture("T6985719f.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719f {\n    abstract class A { abstract void f(List<String> ls); }\n    abstract class B extends A { void f(List<Integer> ls); }\n}\n");
        checkCompile(true, "T6985719f.out", "-XDrawDiagnostics", "T6985719f.java");
    }
}
