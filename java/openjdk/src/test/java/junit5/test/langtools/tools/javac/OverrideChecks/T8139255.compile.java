// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/T8139255.java
class Compile6ee1a00f6380Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("T8139255.out",
                "T8139255.java:13:15: compiler.err.override.incompatible.ret: (compiler.misc.cant.hide: func(), T8139255_1, func(), T8139255), int, void\n1 error\n");
        fixture("T8139255.java",
                "\n\n\n\n\n\n\npublic class T8139255 {\n   static void func() { }\n}\n\nclass T8139255_1  extends T8139255 {\n   static int func() { return 0; }\n}\n");
        checkCompile(true, "T8139255.out", "-XDrawDiagnostics", "T8139255.java");
    }
}
