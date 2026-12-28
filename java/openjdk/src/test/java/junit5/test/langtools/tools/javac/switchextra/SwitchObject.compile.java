// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/SwitchObject.java
class Compilefe80ede177a2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("SwitchObject.out",
                "SwitchObject.java:11:18: compiler.err.constant.label.not.compatible: int, java.lang.Object\nSwitchObject.java:12:18: compiler.err.constant.label.not.compatible: java.lang.String, java.lang.Object\n2 errors\n");
        fixture("SwitchObject.java",
                "\n\n\n\n\n\npublic class SwitchObject {\n\n    private int longSwitch(Object o) {\n        switch (o) {\n            case -1: return 0;\n            case \"\": return 1;\n            default: return 3;\n        }\n    }\n\n}\n");
        checkCompile(true, "SwitchObject.out", "-XDrawDiagnostics", "SwitchObject.java");
    }
}
