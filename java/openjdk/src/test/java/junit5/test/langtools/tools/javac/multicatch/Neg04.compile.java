// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg04.java
class Compiledba0d859dddaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg04.out",
                "Neg04.java:27:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("Neg04.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg04 {\n    static class A extends Exception {}\n    static class B extends Exception {}\n\n    void test() throws B {\n        try {\n            if (true) {\n                throw new A();\n            } else if (false) {\n                throw new B();\n            } else {\n                throw (Throwable)new Exception();\n            }\n        }\n        catch (A e) {}\n        catch (final Exception e) {\n            throw e;\n        }\n        catch (Throwable t) {}\n    }\n}\n");
        checkCompile(true, "Neg04.out", "-XDrawDiagnostics", "Neg04.java");
    }
}
