// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/T6425594.java
class Compile5805b565c6c2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("T6425594.out",
                "T6425594.java:10:28: compiler.warn.self.ref: x\nT6425594.java:11:26: compiler.err.illegal.forward.ref\n1 error\n1 warning\n");
        fixture("T6425594.java",
                "\n\n\n\n\n\n\n\npublic class T6425594 {\n    static int x = T6425594.x;\n    static final int y = z;\n    static final int z = 0;\n}\n");
        checkCompile(true, "T6425594.out", "-XDrawDiagnostics", "-XDuseBeforeDeclarationWarning", "T6425594.java");
    }
}
