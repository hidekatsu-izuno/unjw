// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference50.java
class Compilec949b76e7eb0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference50.out",
                "MethodReference50.java:23:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentType, , , (compiler.misc.location: kindname.class, MethodReference50, null)\n1 error\n");
        fixture("MethodReference50.java",
                "\n\n\n\n\n\n\n\nclass MethodReference50 {\n\n    interface SAM1 {\n        void m();\n    }\n\n    interface SAM2 {\n        void m();\n    }\n\n    void call(SAM1 s) {}\n    void call(SAM2 s) {}\n\n    {\n        call(NonExistentType::m);\n    }\n}\n");
        checkCompile(true, "MethodReference50.out", "-XDrawDiagnostics", "MethodReference50.java");
    }
}
