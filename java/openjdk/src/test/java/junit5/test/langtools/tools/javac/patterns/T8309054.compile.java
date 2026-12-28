// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/T8309054.java
class Compiledb7a6ad86032Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("T8309054.out",
                "T8309054.java:12:24: compiler.err.expected2: :, ->\nT8309054.java:16:26: compiler.err.expected2: :, ->\nT8309054.java:19:35: compiler.err.expected: ')'\nT8309054.java:13:13: compiler.err.switch.mixing.case.types\nT8309054.java:17:13: compiler.err.switch.mixing.case.types\nT8309054.java:21:17: compiler.err.unexpected.type: kindname.variable, kindname.value\n6 errors");
        fixture("T8309054.java",
                "\n\n\n\n\n\n\n\npublic class T8309054  {\n    public void test(Object obj) {\n        boolean t1 = switch (obj) {\n            case Long a[] -> true;\n            default -> false;\n        };\n        boolean t2 = switch (obj) {\n            case Double a[][][][] -> true;\n            default -> false;\n        };\n        if (obj instanceof Float a[][]) {\n        }\n        if (obj instanceof Integer a = Integer.valueOf(0)) {\n        }\n    }\n}");
        checkCompile(true, "T8309054.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "T8309054.java");
    }
}
