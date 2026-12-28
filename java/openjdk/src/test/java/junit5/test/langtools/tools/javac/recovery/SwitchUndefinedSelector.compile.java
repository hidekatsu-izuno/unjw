// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/SwitchUndefinedSelector.java
class Compilee9ac2f0fed6eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("SwitchUndefinedSelector.out",
                "SwitchUndefinedSelector.java:11:17: compiler.err.cant.resolve.location: kindname.variable, undefined, , , (compiler.misc.location: kindname.class, SwitchUndefinedSelector, null)\nSwitchUndefinedSelector.java:16:25: compiler.err.cant.resolve.location: kindname.variable, undefined, , , (compiler.misc.location: kindname.class, SwitchUndefinedSelector, null)\nSwitchUndefinedSelector.java:21:17: compiler.err.cant.resolve.location: kindname.variable, undefined, , , (compiler.misc.location: kindname.class, SwitchUndefinedSelector, null)\nSwitchUndefinedSelector.java:22:41: compiler.err.string.const.req\nSwitchUndefinedSelector.java:23:41: compiler.err.cant.resolve.location: kindname.variable, UNDEF, , , (compiler.misc.location: kindname.class, SwitchUndefinedSelector, null)\n5 errors\n");
        fixture("SwitchUndefinedSelector.java",
                "\n\n\n\n\n\n\npublic class SwitchUndefinedSelector {\n    private static final Object D = null;\n    public void switchTest() {\n        switch (undefined) {\n            case A -> {}\n            case B, C -> {}\n            case D -> {}\n        }\n        var v = switch (undefined) {\n            case A -> 0;\n            case B, C -> 0;\n            case D -> 0;\n        };\n        switch (undefined) {\n            case SwitchUndefinedSelector.D -> {}\n            case SwitchUndefinedSelector.UNDEF -> {}\n        }\n    }\n}\n");
        checkCompile(true, "SwitchUndefinedSelector.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "SwitchUndefinedSelector.java");
    }
}
