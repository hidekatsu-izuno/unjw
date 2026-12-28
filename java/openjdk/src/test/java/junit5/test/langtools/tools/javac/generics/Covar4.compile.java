// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/Covar4.java
class Compile7fc5fa0a96d1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("Covar4.out",
                "Covar4.java:15:20: compiler.err.override.incompatible.ret: (compiler.misc.cant.override: f(), Covar4.B1, f(), Covar4.A1), int, long\n1 error\n");
        fixture("Covar4.java",
                "\n\n\n\n\n\n\n\n\npublic class Covar4 {\n    static class A1 {\n        public long f() { return 12L; }\n    }\n    static class B1 extends A1 {\n        public int f() { return 12; }\n    }\n}\n");
        checkCompile(true, "Covar4.out", "-XDrawDiagnostics", "Covar4.java");
    }
}
