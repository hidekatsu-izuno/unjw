// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7024568/T7024568.java
class Compilef06fcfeb30c2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7024568");
        fixture("T7024568.out",
                "T7024568.java:9:40: compiler.err.cant.resolve.location: kindname.variable, undefined, , , (compiler.misc.location: kindname.class, Main, null)\n1 error\n");
        fixture("T7024568.java",
                "\n\n\n\n\n\nclass Main {\n    void test(Obj o) {\n        o.test(0, 0, 0, 0, 0, 0, 0, 0, undefined);\n    }\n}\n\ninterface Test {\n    public void test(int i1, int i2, int i3, int i4, int i5, int i6, int i7, int i8, String str);\n    public void test(int i1, int i2, int i3, int i4, int i5, int i6, int i7, int i8, long l);\n}\n\ninterface Obj extends Test, A, B, C, D, E {}\ninterface A extends Test {}\ninterface B extends A, Test {}\ninterface C extends A, B, Test {}\ninterface D extends A, B, C, Test {}\ninterface E extends A, B, C, D, Test {}\n");
        checkCompile(true, "T7024568.out", "-XDrawDiagnostics", "T7024568.java");
    }
}
