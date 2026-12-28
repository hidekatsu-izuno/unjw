// OpenJDK 25 compiler fixture: test/langtools/tools/javac/tree/VarWarnPosition.java
class Compile49743053b008Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/tree");
        fixture("VarWarnPosition.out",
                "VarWarnPosition.java:18:14: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\nVarWarnPosition.java:21:18: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\nVarWarnPosition.java:21:28: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\nVarWarnPosition.java:24:18: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\nVarWarnPosition.java:24:30: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\n5 warnings\n");
        fixture("VarWarnPosition.java",
                "\n\n\n\n\n\n\nimport java.util.*;\nimport java.util.function.*;\n\npublic class VarWarnPosition {\n\n    VarWarnPosition() {\n\n        // Test 1\n        @SuppressWarnings(\"deprecation\")\n        List<Depr> deprecatedList = null;\n        for (var deprValue : deprecatedList) { }\n\n        // Test 2\n        Consumer<Depr> c = d -> { };\n\n        // Test 3\n        Consumer<Depr> c2 = (var d) -> { };\n    }\n}\n\n@Deprecated\nclass Depr {}\n");
        checkCompile(false, "VarWarnPosition.out", "-Xlint:deprecation", "-XDrawDiagnostics", "VarWarnPosition.java");
    }
}
