// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/InstanceOf2.java
class Compile13d135d4d2dfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("InstanceOf2.out",
                "InstanceOf2.java:12:29: compiler.err.instanceof.reifiable.not.safe: java.lang.Class<compiler.misc.type.captureof: 1, ? extends InstanceOf2>, java.lang.Class<InstanceOf2>\n1 error\n");
        fixture("InstanceOf2.java",
                "\n\n\n\n\n\n\n\n\npublic class InstanceOf2 {\n    boolean m() {\n        return this.getClass() instanceof Class<InstanceOf2>;\n    }\n}\n");
        checkCompile(true, "InstanceOf2.out", "-XDrawDiagnostics", "InstanceOf2.java");
    }
}
