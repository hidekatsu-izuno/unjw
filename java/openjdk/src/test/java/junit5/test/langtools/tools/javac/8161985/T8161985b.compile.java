// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8161985/T8161985b.java
class Compile675b7460c566Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8161985");
        fixture("T8161985b.out",
                "T8161985b.java:9:18: compiler.err.override.meth: (compiler.misc.cant.override: getClass(), T8161985b, getClass(), java.lang.Object), final\nT8161985b.java:12:22: compiler.err.cant.resolve.location.args: kindname.method, getSimpleName, , , (compiler.misc.location: kindname.class, java.lang.String, null)\n2 errors\n");
        fixture("T8161985b.java",
                "\n\n\n\n\n\n\nclass T8161985b {\n   public String getClass() { return \"\"; }\n\n   void test() {\n      this.getClass().getSimpleName();\n   }\n}\n");
        checkCompile(true, "T8161985b.out", "-XDrawDiagnostics", "T8161985b.java");
    }
}
