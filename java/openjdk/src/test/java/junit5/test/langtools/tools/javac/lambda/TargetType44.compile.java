// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType44.java
class Compile05eb9968efc7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType44.out",
                "TargetType44.java:22:9: compiler.err.cant.apply.symbols: kindname.method, m, @11,{(compiler.misc.inapplicable.method: kindname.method, TargetType44, m(TargetType44.Unary), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.arg.types.in.lambda))),(compiler.misc.inapplicable.method: kindname.method, TargetType44, m(TargetType44.Binary), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.arg.types.in.lambda)))}\nTargetType44.java:25:9: compiler.err.cant.apply.symbols: kindname.method, m, @11,{(compiler.misc.inapplicable.method: kindname.method, TargetType44, m(TargetType44.Unary), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.arg.types.in.lambda))),(compiler.misc.inapplicable.method: kindname.method, TargetType44, m(TargetType44.Binary), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.arg.types.in.lambda)))}\n2 errors\n");
        fixture("TargetType44.java",
                "\n\n\n\n\n\n\nclass TargetType44 {\n\n    interface Unary {\n        void m(int i1);\n    }\n\n    interface Binary {\n        void m(int i1, int i2);\n    }\n\n    void m(Unary u) { }\n    void m(Binary u) { }\n\n    void test() {\n        m(()-> { new Object() { }; }); //fail\n        m(x -> { new Object() { }; }); //ok\n        m((x, y) -> { new Object() { }; }); //ok\n        m((x, y, z) -> { new Object() { }; }); //fail\n    }\n}\n");
        checkCompile(true, "TargetType44.out", "-XDrawDiagnostics", "TargetType44.java");
    }
}
