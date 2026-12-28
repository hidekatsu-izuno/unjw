// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6294779/T6294779c.java
class Compile7040eac8819dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6294779");
        fixture("T6294779c.out",
                "T6294779c.java:29:5: compiler.err.types.incompatible: T6294779c.I2, T6294779c.I1, (compiler.misc.incompatible.diff.ret: get, )\n1 error\n");
        fixture("T6294779c.java",
                "\n\n\n\n\n\n\n\npublic class T6294779c<X> {\n\n    interface A {}\n\n    interface B {}\n\n    interface C {}\n\n    interface I1 {\n        T6294779c<? extends A> get();\n    }\n\n    interface I2 {\n        T6294779c<? extends B> get();\n    }\n\n    interface I3 {\n        T6294779c<? extends C> get();\n    }\n\n    interface I4 extends I1, I2, I3 {}\n}\n");
        checkCompile(true, "T6294779c.out", "-XDrawDiagnostics", "T6294779c.java");
    }
}
