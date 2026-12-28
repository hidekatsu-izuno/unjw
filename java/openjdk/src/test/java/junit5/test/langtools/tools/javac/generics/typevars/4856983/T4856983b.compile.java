// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/4856983/T4856983b.java
class Compile66adcdec0547Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/4856983");
        fixture("T4856983b.out",
                "T4856983b.java:12:24: compiler.err.types.incompatible: I2, I1, (compiler.misc.incompatible.diff.ret: m, )\n1 error\n");
        fixture("T4856983b.java",
                "\n\n\n\n\n\n\n\ninterface I1 { Number m(); }\ninterface I2 { String m(); }\n\npublic class T4856983b<T extends I1 & I2> {}\n");
        checkCompile(true, "T4856983b.out", "-XDrawDiagnostics", "T4856983b.java");
    }
}
