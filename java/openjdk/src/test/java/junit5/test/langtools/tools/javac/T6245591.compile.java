// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6245591.java
class Compilec9de84a020f4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6245591.out",
                "T6245591.java:8:5: compiler.warn.missing.deprecated.annotation\nT6245591.java:15:27: compiler.warn.has.been.deprecated: WINTER, Season\n2 warnings\n");
        fixture("T6245591.java",
                "\n\n\n\n\nenum Season {\n    /** @deprecated */\n    WINTER, SPRING, SUMMER, FALL;\n}\nenum Season1 {\n    WINTER, SPRING, SUMMER, FALL;\n}\nclass T6245591 {\n    void m() {\n        Season s1 = Season.WINTER;    // ref to WINTER should be deprecated\n        Season1 s2 = Season1.WINTER;  // nothing here should be deprecated;\n                                      // @deprecated should not leak out of Season\n    }\n}\n");
        checkCompile(false, "T6245591.out", "-XDrawDiagnostics", "-Xlint:all", "T6245591.java");
    }
}
