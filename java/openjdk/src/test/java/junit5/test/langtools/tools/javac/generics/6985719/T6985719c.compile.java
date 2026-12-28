// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719c.java
class Compile70e442c71e5aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719c.out",
                "T6985719c.java:14:5: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719c.B, f, java.util.List<java.lang.String>, T6985719c.A\n1 error\n");
        fixture("T6985719c.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719c {\n    interface A { void f(List<String> ls); }\n    interface B<X> { void f(List<X> ls); }\n    interface C extends A,B<Integer> {}\n}\n");
        checkCompile(true, "T6985719c.out", "-XDrawDiagnostics", "T6985719c.java");
    }
}
