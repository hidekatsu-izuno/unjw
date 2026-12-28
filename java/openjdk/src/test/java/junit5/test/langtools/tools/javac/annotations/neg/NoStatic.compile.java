// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoStatic.java
class Compile87ca0e96fae9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoStatic.out",
                "NoStatic.java:9:16: compiler.err.mod.not.allowed.here: static\nNoStatic.java:9:20: compiler.err.intf.meth.cant.have.body\n2 errors\n");
        fixture("NoStatic.java",
                "\n\n\n\n\n\n\n@interface NoStatic {\n    static int m() {return 0;}\n}\n");
        checkCompile(true, "NoStatic.out", "-XDrawDiagnostics", "NoStatic.java");
    }
}
