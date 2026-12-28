// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z15.java
class Compilec1c9474d6f56Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z15.out",
                "Z15.java:11:36: compiler.err.expression.not.allowable.as.annotation.value\n1 error\n");
        fixture("Z15.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    String a() default \"foo\".intern();\n}\n");
        checkCompile(true, "Z15.out", "-XDrawDiagnostics", "Z15.java");
    }
}
