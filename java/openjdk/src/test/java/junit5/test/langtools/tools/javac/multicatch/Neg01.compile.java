// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg01.java
class Compile98b807321d88Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg01.out",
                "Neg01.java:22:19: compiler.err.except.never.thrown.in.try: Neg01.B2\n1 error\n");
        fixture("Neg01.java",
                "\n\n\n\n\n\n\n\n\nclass Neg01 {\n    static class A extends Exception {}\n    static class B1 extends A {}\n    static class B2 extends A {}\n\n    class Test {\n        void m() throws A {\n            try {\n                throw new B1();\n            } catch (final A ex1) {\n                try {\n                    throw ex1; // used to throw A, now throws B1!\n                } catch (B2 ex2) { }//unreachable\n            }\n        }\n    }\n}\n");
        checkCompile(true, "Neg01.out", "-XDrawDiagnostics", "Neg01.java");
    }
}
