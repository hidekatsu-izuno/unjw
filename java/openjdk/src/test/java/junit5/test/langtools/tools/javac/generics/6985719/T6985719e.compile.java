// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719e.java
class Compile0d6873996b4eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719e.out",
                "T6985719e.java:13:34: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719e.B, f, java.util.List<java.lang.String>, T6985719e.A\n1 error\n");
        fixture("T6985719e.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719e {\n    interface A { void f(List<String> ls); }\n    interface B extends A { void f(List<Integer> ls); }\n}\n");
        checkCompile(true, "T6985719e.out", "-XDrawDiagnostics", "T6985719e.java");
    }
}
