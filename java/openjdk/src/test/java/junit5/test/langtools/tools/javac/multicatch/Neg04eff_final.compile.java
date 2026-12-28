// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg04eff_final.java
class Compilecd44896e4c77Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg04eff_final.out",
                "Neg04eff_final.java:27:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("Neg04eff_final.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg04eff_final {\n    static class A extends Exception {}\n    static class B extends Exception {}\n\n    void test() throws B {\n        try {\n            if (true) {\n                throw new A();\n            } else if (false) {\n                throw new B();\n            } else {\n                throw (Throwable)new Exception();\n            }\n        }\n        catch (A e) {}\n        catch (Exception e) {\n            throw e;\n        }\n        catch (Throwable t) {}\n    }\n}\n");
        checkCompile(true, "Neg04eff_final.out", "-XDrawDiagnostics", "Neg04eff_final.java");
    }
}
