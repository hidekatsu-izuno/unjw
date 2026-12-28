// OpenJDK 25 compiler fixture: test/langtools/tools/doclint/CrashInAnnotateTest.java
class Compilefe7a97d2037bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/doclint");
        fixture("CrashInAnnotateTest.out",
                "CrashInAnnotateTest.java:10:20: compiler.err.proc.messager: annotations not allowed\nCrashInAnnotateTest.java:11:37: compiler.err.proc.messager: syntax error in reference\nCrashInAnnotateTest.java:16:39: compiler.err.proc.messager: annotations not allowed\nCrashInAnnotateTest.java:21:23: compiler.err.proc.messager: syntax error in reference\nCrashInAnnotateTest.java:24:54: compiler.err.proc.messager: syntax error in reference\nCrashInAnnotateTest.java:25:37: compiler.err.proc.messager: syntax error in reference\n6 errors");
        fixture("CrashInAnnotateTest.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\n/** {@link #equals(@Deprecated Object)}\n *  {@link java.util.Map.@Deprecated Entry#getKey()}\n */\nclass CrashInAnnotateTest {\n}\n\n/** {@link #compare(Object, List<List<@Deprecated Object>>)} */\nclass CrashInAnnotateTest2 {\n    void compare(Object o, List<List<Object>> l) {}\n}\n\n/** {@link @Deprecated java.lang.Object#hashCode()} */\nclass CrashInAnnotateTest3 { }\n\n/** {@link CrashInAnnotateTest4.@java.lang.Deprecated Inner#aField}\n *  {@link java.util.Map.@Deprecated#getKey()}\n */\nclass CrashInAnnotateTest4 {\n    class Inner {\n        Object aField;\n    }\n}");
        fixture("multipackage/p2/Test2.java", "/*/nodynamiccopyright/*/\npackage p2;\n\n/**<html>*/\npublic class Test2 {}\n");
        checkCompile(true, "CrashInAnnotateTest.out", "-Xdoclint:all,-missing", "-XDrawDiagnostics", "CrashInAnnotateTest.java");
    }
}
