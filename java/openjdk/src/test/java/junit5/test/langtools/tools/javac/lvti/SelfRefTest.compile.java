// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lvti/SelfRefTest.java
class Compile64bb6f2aef88Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lvti");
        fixture("SelfRefTest.out",
                "SelfRefTest.java:16:12: compiler.err.cant.infer.local.var.type: x, (compiler.misc.local.self.ref)\nSelfRefTest.java:17:53: compiler.err.already.defined: kindname.variable, y, kindname.method, test(boolean)\nSelfRefTest.java:18:12: compiler.err.cant.infer.local.var.type: z, (compiler.misc.local.self.ref)\n3 errors\n");
        fixture("SelfRefTest.java",
                "\n\n\n\n\n\n\nimport java.util.function.Function;\n\nclass SelfRefTest {\n\n        int q() { return 42; }\n    int m(int t) { return t; }\n\n    void test(boolean cond) {\n       var x = cond ? x : x; //error - self reference\n       var y = (Function<Integer, Integer>)(Integer y) -> y; //error - bad shadowing\n       var z = (Runnable)() -> { int z2 = m(z); }; //error - self reference\n       var w = new Object() { int w = 42; void test() { int w2 = w; } }; //ok\n       int u = u; //ok\n       int q = q(); //ok\n    }\n}\n");
        checkCompile(true, "SelfRefTest.out", "-XDrawDiagnostics", "SelfRefTest.java");
    }
}
