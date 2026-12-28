// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg03.java
class Compile118236c15c64Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg03.out",
                "Neg03.java:27:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("Neg03.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg03 {\n\n    static class A extends Exception { public void m() {}; public Object f;}\n    static class B1 extends A {}\n    static class B2 extends A {}\n\n    void m() throws B1, B2 {\n        try {\n            if (true) {\n                throw new B1();\n            }\n            else {\n                throw new B2();\n            }\n        } catch (Exception ex) {\n            ex = new B2(); //effectively final analysis disabled!\n            throw ex;\n        }\n    }\n}\n");
        checkCompile(true, "Neg03.out", "-XDrawDiagnostics", "Neg03.java");
    }
}
