// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/4856983/T4856983a.java
class Compileaa0cbe2410a3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/4856983");
        fixture("T4856983a.out",
                "T4856983a.java:13:6: compiler.err.types.incompatible: I2, I1, (compiler.misc.incompatible.diff.ret: m, )\n1 error\n");
        fixture("T4856983a.java",
                "\n\n\n\n\n\n\n\ninterface I1 { Number m(); }\ninterface I2 { String m(); }\n\npublic class T4856983a {\n    <T extends I1 & I2> T f() { return null; }\n}\n");
        checkCompile(true, "T4856983a.out", "-XDrawDiagnostics", "T4856983a.java");
    }
}
