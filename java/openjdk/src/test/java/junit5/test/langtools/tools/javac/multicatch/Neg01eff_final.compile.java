// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg01eff_final.java
class Compilee23c3adb054aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg01eff_final.out",
                "Neg01eff_final.java:22:19: compiler.err.except.never.thrown.in.try: Neg01eff_final.B2\n1 error\n");
        fixture("Neg01eff_final.java",
                "\n\n\n\n\n\n\n\n\nclass Neg01eff_final {\n    static class A extends Exception {}\n    static class B1 extends A {}\n    static class B2 extends A {}\n\n    class Test {\n        void m() throws A {\n            try {\n                throw new B1();\n            } catch (A ex1) {\n                try {\n                    throw ex1; // used to throw A, now throws B1!\n                } catch (B2 ex2) { }//unreachable\n            }\n        }\n    }\n}\n");
        checkCompile(true, "Neg01eff_final.out", "-XDrawDiagnostics", "Neg01eff_final.java");
    }
}
