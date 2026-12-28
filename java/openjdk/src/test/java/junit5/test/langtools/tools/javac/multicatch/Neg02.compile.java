// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg02.java
class Compile114a02ca3124Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg02.out",
                "Neg02.java:24:13: compiler.err.multicatch.parameter.may.not.be.assigned: ex\n1 error\n");
        fixture("Neg02.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg02 {\n    static class A extends Exception {}\n    static class B extends Exception {}\n\n    void m() {\n        try {\n            if (true) {\n                throw new A();\n            }\n            else {\n                throw new B();\n            }\n        } catch (final A | B ex) {\n            ex = new B();\n        }\n    }\n}\n");
        checkCompile(true, "Neg02.out", "-XDrawDiagnostics", "Neg02.java");
    }
}
