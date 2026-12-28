// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lvti/T8200199.java
class Compile4a0d674bada6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lvti");
        fixture("T8200199.out",
                "T8200199.java:21:13: compiler.warn.local.redundant.type\nT8200199.java:22:18: compiler.warn.local.redundant.type\nT8200199.java:23:23: compiler.warn.local.redundant.type\n- compiler.err.warnings.and.werror\n1 error\n3 warnings\n");
        fixture("T8200199.java",
                "\n\n\n\n\n\n\nclass T8200199 {\n\n    class Resource implements AutoCloseable {\n        public void close() {};\n    }\n\n    public void implicit() {\n        var i = 33;\n        for (var x = 0 ; x < 10 ; x++) { }\n        try (var r = new Resource()) { }\n    }\n\n    public void explicit() {\n        int i = 33;\n        for (int x = 0 ; x < 10 ; x++) { }\n        try (Resource r = new Resource()) { }\n    }\n}\n");
        checkCompile(true, "T8200199.out", "-Werror", "-XDfind=local", "-XDrawDiagnostics", "T8200199.java");
    }
}
