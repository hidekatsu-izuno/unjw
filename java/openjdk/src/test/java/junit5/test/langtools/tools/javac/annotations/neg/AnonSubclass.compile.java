// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/AnonSubclass.java
class Compileab7c185b59f5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("AnonSubclass.out",
                "AnonSubclass.java:10:15: compiler.err.expression.not.allowable.as.annotation.value\n1 error\n");
        fixture("AnonSubclass.java",
                "\n\n\n\n\n\n\n\n\n@AnonSubclass(new Object(){})\n@interface AnonSubclass {\n    String value();\n}\n");
        checkCompile(true, "AnonSubclass.out", "-XDrawDiagnostics", "AnonSubclass.java");
    }
}
