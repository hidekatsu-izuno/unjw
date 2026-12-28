// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrAndTypeVariables.java
class Compile4dbbef39881fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrAndTypeVariables.out",
                "TwrAndTypeVariables.java:20:14: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: S, java.lang.AutoCloseable))\n1 error\n");
        fixture("TwrAndTypeVariables.java",
                "\n\n\n\n\n\n\npublic class TwrAndTypeVariables {\n\n    // positive\n    public static <S extends Readable & AutoCloseable,\n                   T extends Appendable & AutoCloseable>\n    void copy(S s, T t) throws Exception {\n        try (s; t;) {\n        }\n    }\n\n    // negative\n    public static <S> void copy(S s) throws Exception {\n        try (s) {\n        }\n    }\n}\n");
        checkCompile(true, "TwrAndTypeVariables.out", "-XDrawDiagnostics", "TwrAndTypeVariables.java");
    }
}
