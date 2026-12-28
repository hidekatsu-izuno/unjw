// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/EnumProtectedConstructor.java
class Compile7679d72fc523Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("EnumProtectedConstructor.out",
                "EnumProtectedConstructor.java:16:15: compiler.err.mod.not.allowed.here: protected\n1 error\n");
        fixture("EnumProtectedConstructor.java",
                "\n\n\n\n\n\n\n\n\nenum EnumProtectedConstructor {\n    RED(255, 0, 0),\n    GREEN(0, 255, 0),\n    BLUE(0, 0, 255);\n\n    private int r, g, b;\n    protected EnumProtectedConstructor(int r, int g, int b) {\n        this.r = r;\n        this.g = g;\n        this.b = b;\n    }\n}\n");
        checkCompile(true, "EnumProtectedConstructor.out", "-XDrawDiagnostics", "EnumProtectedConstructor.java");
    }
}
