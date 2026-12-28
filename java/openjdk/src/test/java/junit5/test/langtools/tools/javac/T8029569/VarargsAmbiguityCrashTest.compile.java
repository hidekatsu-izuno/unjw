// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8029569/VarargsAmbiguityCrashTest.java
class Compilec1e95bd03188Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8029569");
        fixture("VarargsAmbiguityCrashTest.out",
                "VarargsAmbiguityCrashTest.java:11:9: compiler.err.ref.ambiguous: m2, kindname.method, m2(java.lang.Exception...), VarargsAmbiguityCrashTest, kindname.method, m2(java.lang.Long,java.lang.Exception...), VarargsAmbiguityCrashTest\n1 error\n");
        fixture("VarargsAmbiguityCrashTest.java",
                "\n\n\n\n\n\n\n\npublic class VarargsAmbiguityCrashTest {\n    void m1() {\n        m2(null, new Exception());\n    }\n\n    void m2(Long l) {}\n\n    void m2(Exception... exception) {}\n\n    void m2(Long l, Exception... exception) {}\n}\n");
        checkCompile(true, "VarargsAmbiguityCrashTest.out", "-XDrawDiagnostics", "VarargsAmbiguityCrashTest.java");
    }
}
