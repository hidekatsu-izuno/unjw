// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8157149/T8157149a.java
class Compileecde77524e7fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8157149");
        fixture("T8157149a.out",
                "T8157149a.java:19:28: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.IOException\nT8157149a.java:26:28: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.IOException\n2 errors\n");
        fixture("T8157149a.java",
                "\n\n\n\n\n\n\n\nimport java.io.IOException;\n\nclass T8157149a {\n   <Z extends Throwable> Z m_T() throws Z { return null; }\n   <Z extends Exception> Z m_E() throws Z { return null; }\n\n   void test_T() {\n       Throwable t1 = m_T();\n       Exception t2 = m_T();\n       RuntimeException t3 = m_T();\n       IOException t4 = m_T(); //thrown not caught\n   }\n\n   void test_E() {\n       Throwable t1 = m_E();\n       Exception t2 = m_E();\n       RuntimeException t3 = m_E();\n       IOException t4 = m_E(); //thrown not caught\n   }\n}\n");
        checkCompile(true, "T8157149a.out", "-XDrawDiagnostics", "T8157149a.java");
    }
}
