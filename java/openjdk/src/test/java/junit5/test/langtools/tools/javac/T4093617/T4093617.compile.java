// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4093617/T4093617.java
class Compilee41416c6ff02Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T4093617");
        fixture("T4093617.out",
                "Object.java:9:16: compiler.err.no.superclass: java.lang.Object\n1 error\n");
        fixture("java/lang/Object.java",
                "/*\n * /nodynamiccopyright/\n * See ../T4093617.java\n */\n\npackage java.lang;\n\nclass Object {\n    Object() { super(); }\n}\n");
        checkCompile(true, "T4093617.out", "-XDrawDiagnostics", "java/lang/Object.java");
    }
}
