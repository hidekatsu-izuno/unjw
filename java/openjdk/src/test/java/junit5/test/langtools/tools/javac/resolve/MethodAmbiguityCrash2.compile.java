// OpenJDK 25 compiler fixture: test/langtools/tools/javac/resolve/MethodAmbiguityCrash2.java
class Compile21b569b94fa9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/resolve");
        fixture("MethodAmbiguityCrash2.out",
                "MethodAmbiguityCrash2.java:23:18: compiler.err.cant.ref.before.ctor.called: op()\n1 error\n");
        fixture("MethodAmbiguityCrash2.java",
                "\n\n\n\n\n\npublic class MethodAmbiguityCrash2 {\n\n    public interface A {\n        int op();\n    }\n\n    public abstract static class B {\n        public abstract int op();\n    }\n\n    public abstract static class C extends B implements A {\n\n        public C(int x) {\n        }\n\n        public C() {\n            this(op());     // compile should fail here\n        }\n    }\n}\n");
        checkCompile(true, "MethodAmbiguityCrash2.out", "-XDrawDiagnostics", "MethodAmbiguityCrash2.java");
    }
}
