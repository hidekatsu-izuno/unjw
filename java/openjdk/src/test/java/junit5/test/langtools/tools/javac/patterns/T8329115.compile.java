// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/T8329115.java
class Compilee8040e516a16Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("T8329115.out",
                "T8329115.java:14:17: compiler.err.return.outside.switch.expression\nT8329115.java:12:16: compiler.err.switch.expression.no.result.expressions\n2 errors\n");
        fixture("T8329115.java",
                "\n\n\n\n\n\npublic class T8329115 {\n    record R1() {}\n    record R2() {}\n\n    int test() {\n        return switch (new R1()) {\n            case R1() -> {\n                return switch (new R2()) { // crashes, instead it should just be the error: attempt to return out of a switch expression\n                    case R2() -> 1;\n                };\n            }\n        };\n    }\n}\n");
        checkCompile(true, "T8329115.out", "-XDrawDiagnostics", "-XDdev", "T8329115.java");
    }
}
