// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/7039014/T7039014.java
class Compilec862e66a7316Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/7039014");
        fixture("T7039014.out",
                "T7039014.java:17:5: compiler.err.incompatible.diff.ret.same.type: T7039014.A1<java.lang.String>, m, java.lang.String\nT7039014.java:27:5: compiler.err.incompatible.diff.ret.same.type: T7039014.A2<java.lang.String>, m, java.lang.String\n2 errors\n");
        fixture("T7039014.java",
                "\n\n\n\n\n\n\npublic class T7039014 {\n\n// Test 1: this should fail to compile\n\n    interface A1<T> {\n        byte m(String x);\n        char m(T x);\n    }\n\n    interface B1 extends A1<String> {\n    }\n\n// Test 2: this should fail to compile\n\n    interface A2<T> {\n        default byte m(String x) { return 0; }\n        char m(T x);\n    }\n\n    interface B2 extends A2<String> {\n    }\n\n// Test 3: this should compile\n\n    interface A3<T> {\n        private byte m(String x) { return 0; }\n        char m(T x);\n    }\n\n    interface B3 extends A3<String> {\n    }\n}\n");
        checkCompile(true, "T7039014.out", "-XDrawDiagnostics", "T7039014.java");
    }
}
