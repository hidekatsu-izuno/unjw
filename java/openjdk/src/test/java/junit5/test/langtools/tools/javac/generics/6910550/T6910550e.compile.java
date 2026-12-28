// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6910550/T6910550e.java
class Compile6ac25676c201Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6910550");
        fixture("T6910550e.out",
                "T6910550e.java:14:16: compiler.err.name.clash.same.erasure: <X,Y>m(T6910550e.Pair<X,Y>), <X>m(T6910550e.Pair<X,X>)\n1 error\n");
        fixture("T6910550e.java",
                "\n\n\n\n\n\n\n\n\nclass T6910550e {\n    static class Pair<X,Y> {}\n\n    <X> void m(Pair<X,X> x) {}\n    <X,Y> void m(Pair<X,Y> y) {}\n\n   { m(new Pair<String,String>());\n     m(new Pair<String,Integer>()); }\n}\n");
        checkCompile(true, "T6910550e.out", "-XDrawDiagnostics", "T6910550e.java");
    }
}
