// OpenJDK 25 compiler fixture: test/langtools/tools/javac/capture/T6594284.java
class Compile94a7b4f5dc2fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/capture");
        fixture("T6594284.out",
                "T6594284.java:18:24: compiler.err.not.within.bounds: ? extends T6594284.E, T\n1 error\n");
        fixture("T6594284.java",
                "\n\n\n\n\n\n\n\n\npublic class T6594284 {\n    class A{ public void a(){}}\n    class B extends A{ public void b(){}}\n    interface I{ void i();}\n    interface I1 { void i1(); }\n    class E extends B implements I{ public void i(){};}\n\n    class C<W extends B & I1, T extends W>{\n        C<? extends I, ? extends E> arg;\n    }\n}\n");
        checkCompile(true, "T6594284.out", "-XDrawDiagnostics", "T6594284.java");
    }
}
