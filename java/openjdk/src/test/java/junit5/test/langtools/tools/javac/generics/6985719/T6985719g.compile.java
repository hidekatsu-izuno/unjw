// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6985719/T6985719g.java
class Compilefa4a8b3d85a8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6985719");
        fixture("T6985719g.out",
                "T6985719g.java:13:42: compiler.err.name.clash.same.erasure.no.override: f, java.util.List<java.lang.Integer>, T6985719g.B, f, java.util.List<java.lang.String>, T6985719g.A\n1 error\n");
        fixture("T6985719g.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6985719g {\n    interface A<X> { void f(List<X> ls); }\n    interface B extends A<String> { void f(List<Integer> ls); }\n}\n");
        checkCompile(true, "T6985719g.out", "-XDrawDiagnostics", "T6985719g.java");
    }
}
