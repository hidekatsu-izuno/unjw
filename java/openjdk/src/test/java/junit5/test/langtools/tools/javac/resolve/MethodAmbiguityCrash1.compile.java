// OpenJDK 25 compiler fixture: test/langtools/tools/javac/resolve/MethodAmbiguityCrash1.java
class Compile70585c18e93eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/resolve");
        fixture("MethodAmbiguityCrash1.out",
                "MethodAmbiguityCrash1.java:20:20: compiler.err.non-static.cant.be.ref: kindname.method, op()\n1 error\n");
        fixture("MethodAmbiguityCrash1.java",
                "\n\n\n\n\n\npublic class MethodAmbiguityCrash1 {\n\n    public interface A {\n        int op();\n    }\n\n    public abstract static class B {\n        abstract int op();\n    }\n\n    public abstract static class C extends B implements A {\n\n        public static int test() {\n            return op();    // compile should fail here\n        }\n    }\n}\n");
        checkCompile(true, "MethodAmbiguityCrash1.out", "-XDrawDiagnostics", "MethodAmbiguityCrash1.java");
    }
}
