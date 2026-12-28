// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchnull/SwitchNullDisabled.java
class Compile77ffcfc03400Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchnull");
        fixture("SwitchNullDisabled.out",
                "SwitchNullDisabled.java:12:18: compiler.err.feature.not.supported.in.source: (compiler.misc.feature.case.null), 20, 21\n1 error\n");
        fixture("SwitchNullDisabled.java",
                "\n\n\n\n\n\n\n\npublic class SwitchNullDisabled {\n    private int switchNull(String str) {\n        switch (str) {\n            case null: return 0;\n            case \"\": return 1;\n            default: return 2;\n        }\n    }\n}\n");
        checkCompile(true, "SwitchNullDisabled.out", "-XDrawDiagnostics", "--release", "20", "SwitchNullDisabled.java");
        checkCompile(false, null, "SwitchNullDisabled.java");
    }
}
