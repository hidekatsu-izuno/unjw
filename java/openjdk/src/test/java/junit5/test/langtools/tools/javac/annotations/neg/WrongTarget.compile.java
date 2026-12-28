// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/WrongTarget.java
class Compilee6359c5921eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("WrongTarget.out",
                "WrongTarget.java:16:1: compiler.err.annotation.type.not.applicable\n1 error\n");
        fixture("WrongTarget.java",
                "\n\n\n\n\n\n\n\n\nimport static java.lang.annotation.ElementType.*;\n\n@java.lang.annotation.Target({FIELD})\n@interface foo {\n}\n\n@foo\npublic class WrongTarget {\n}\n");
        checkCompile(true, "WrongTarget.out", "-XDrawDiagnostics", "WrongTarget.java");
    }
}
