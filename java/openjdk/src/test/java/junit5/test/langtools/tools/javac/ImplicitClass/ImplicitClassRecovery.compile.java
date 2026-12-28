// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ImplicitClass/ImplicitClassRecovery.java
class Compile6ddb49746104Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ImplicitClass");
        fixture("ImplicitClassRecovery.out",
                "ImplicitClassRecovery.java:8:33: compiler.err.expected: ';'\n1 error\n");
        fixture("ImplicitClassRecovery.java",
                "\n\n\n\n\npublic void main() {\n    //the following is intentionally missing a semicolon:\n    System.err.println(\"Hello!\")\n}\n");
        checkCompile(true, "ImplicitClassRecovery.out", "-XDrawDiagnostics", "ImplicitClassRecovery.java");
    }
}
