// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference21.java
class Compilee04e8cc6a64cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference21.out",
                "MethodReference21.java:18:13: compiler.err.cant.resolve.location: kindname.variable, NonExistentType, , , (compiler.misc.location: kindname.class, MethodReference21, null)\nMethodReference21.java:21:14: compiler.err.cant.resolve.location: kindname.variable, NonExistentType, , , (compiler.misc.location: kindname.class, MethodReference21, null)\n2 errors\n");
        fixture("MethodReference21.java",
                "\n\n\n\n\n\n\n\n\nclass MethodReference21 {\n\n    interface SAM {\n        void m();\n    }\n\n    void call(SAM s) {}\n\n    SAM s = NonExistentType::m;\n\n    {\n        call(NonExistentType::m);\n    }\n}\n");
        checkCompile(true, "MethodReference21.out", "-XDrawDiagnostics", "MethodReference21.java");
    }
}
