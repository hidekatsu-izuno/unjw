// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/LocalEnum.java
class Compilee34da5ae34a7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("LocalEnum.out",
                "LocalEnum.java:12:9: compiler.err.local.enum\n1 error\n");
        fixture("LocalEnum.java",
                "\n\n\n\n\n\n\n\n\npublic class LocalEnum {\n    void f() {\n        enum B {}\n    }\n}\n");
        checkCompile(true, "LocalEnum.out", "-XDrawDiagnostics", "--release", "15", "LocalEnum.java");
        checkCompile(false, null, "LocalEnum.java");
    }
}
