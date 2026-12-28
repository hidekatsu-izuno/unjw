// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Constant.java
class Compilea87ac21c3534Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Constant.out",
                "Constant.java:12:9: compiler.err.attribute.value.must.be.constant\n1 error\n");
        fixture("Constant.java",
                "\n\n\n\n\n\n\n\n\npackage Constant;\n\n@T(a = X.x)\n@interface T {\n    int a();\n}\n\nclass X {\n    static int x;\n}\n");
        checkCompile(true, "Constant.out", "-XDrawDiagnostics", "Constant.java");
    }
}
