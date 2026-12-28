// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InterfaceInInner.java
class Compilef1a551adf1aeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InterfaceInInner.out",
                "InterfaceInInner.java:13:13: compiler.err.icls.cant.have.static.decl: foo\n1 error\n");
        fixture("InterfaceInInner.java",
                "\n\n\n\n\n\n\n\n\nclass InterfaceInInner {\n    InterfaceInInner() {\n        class foo {\n            interface A {\n            }\n        }\n    }\n}\n");
        checkCompile(true, "InterfaceInInner.out", "-XDrawDiagnostics", "--release", "15", "InterfaceInInner.java");
        checkCompile(false, null, "InterfaceInInner.java");
    }
}
