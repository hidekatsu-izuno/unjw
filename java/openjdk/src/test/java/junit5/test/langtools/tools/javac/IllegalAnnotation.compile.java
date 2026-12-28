// OpenJDK 25 compiler fixture: test/langtools/tools/javac/IllegalAnnotation.java
class Compile7e78d8c1900aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("IllegalAnnotation.out",
                "IllegalAnnotation.java:10:10: compiler.err.annotation.decl.not.allowed.here\n1 error\n");
        fixture("IllegalAnnotation.java",
                "\n\n\n\n\n\n\nclass IllegalAnnotation {\n    {\n        @interface SomeAnnotation { }\n    }\n}\n");
        checkCompile(true, "IllegalAnnotation.out", "-XDrawDiagnostics", "IllegalAnnotation.java");
    }
}
