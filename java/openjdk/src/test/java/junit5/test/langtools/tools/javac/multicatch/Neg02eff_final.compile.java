// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg02eff_final.java
class Compiled0ab5a2a0c83Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg02eff_final.out",
                "Neg02eff_final.java:24:13: compiler.err.multicatch.parameter.may.not.be.assigned: ex\n1 error\n");
        fixture("Neg02eff_final.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg02eff_final {\n    static class A extends Exception {}\n    static class B extends Exception {}\n\n    void m() {\n        try {\n            if (true) {\n                throw new A();\n            }\n            else {\n                throw new B();\n            }\n        } catch (A | B ex) {\n            ex = new B();\n        }\n    }\n}\n");
        checkCompile(true, "Neg02eff_final.out", "-XDrawDiagnostics", "Neg02eff_final.java");
    }
}
