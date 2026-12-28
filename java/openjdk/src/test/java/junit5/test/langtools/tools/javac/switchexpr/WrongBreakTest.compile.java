// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/WrongBreakTest.java
class Compile96525bb1fb4dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("WrongBreakTest.out",
                "WrongBreakTest.java:13:41: compiler.err.illegal.start.of.expr\nWrongBreakTest.java:12:39: compiler.err.break.outside.switch.expression\nWrongBreakTest.java:12:17: compiler.err.switch.expression.no.result.expressions\nWrongBreakTest.java:13:9: compiler.err.ref.ambiguous: test, kindname.method, test(int), WrongBreakTest, kindname.method, test(java.lang.Object), WrongBreakTest\nWrongBreakTest.java:15:13: compiler.err.no.switch.expression\nWrongBreakTest.java:18:13: compiler.err.no.switch.expression\n6 errors\n");
        fixture("WrongBreakTest.java",
                "\n\n\n\n\n\n\npublic class WrongBreakTest {\n\n    void test(int i) {\n        int s = 0;\n        int j = switch (s) { default: break; };\n        test(switch (s) { default: yield; });\n        Runnable r = () -> {\n            yield 15;\n        };\n        while (true) {\n            yield 15;\n        }\n    }\n\n    void test(Object o) {}\n}\n");
        checkCompile(true, "WrongBreakTest.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "WrongBreakTest.java");
    }
}
