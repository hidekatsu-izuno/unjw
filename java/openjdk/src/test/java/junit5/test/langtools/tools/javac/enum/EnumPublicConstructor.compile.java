// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/EnumPublicConstructor.java
class Compile69adab3115c7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("EnumPublicConstructor.out",
                "EnumPublicConstructor.java:16:12: compiler.err.mod.not.allowed.here: public\n1 error\n");
        fixture("EnumPublicConstructor.java",
                "\n\n\n\n\n\n\n\n\nenum EnumPublicConstructor {\n    RED(255, 0, 0),\n    GREEN(0, 255, 0),\n    BLUE(0, 0, 255);\n\n    private int r, g, b;\n    public EnumPublicConstructor(int r, int g, int b) {\n        this.r = r;\n        this.g = g;\n        this.b = b;\n    }\n}\n");
        checkCompile(true, "EnumPublicConstructor.out", "-XDrawDiagnostics", "EnumPublicConstructor.java");
    }
}
