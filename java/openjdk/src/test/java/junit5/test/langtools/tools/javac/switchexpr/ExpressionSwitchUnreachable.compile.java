// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/ExpressionSwitchUnreachable.java
class Compilefa329066f364Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("ExpressionSwitchUnreachable.out",
                "ExpressionSwitchUnreachable.java:15:17: compiler.err.unreachable.stmt\nExpressionSwitchUnreachable.java:22:17: compiler.err.unreachable.stmt\nExpressionSwitchUnreachable.java:30:17: compiler.err.unreachable.stmt\nExpressionSwitchUnreachable.java:37:17: compiler.err.unreachable.stmt\nExpressionSwitchUnreachable.java:45:17: compiler.err.unreachable.stmt\nExpressionSwitchUnreachable.java:52:17: compiler.err.unreachable.stmt\n6 errors");
        fixture("ExpressionSwitchUnreachable.java",
                "\n\n\n\n\n\n\npublic class ExpressionSwitchUnreachable {\n\n    public static void meth() {\n        int z = 42;\n        int i = switch (z) {\n            case 0 -> {\n                yield 42;\n                System.out.println(\"Unreachable\");  //Unreachable\n            }\n            default -> 0;\n        };\n        i = switch (z) {\n            case 0 -> {\n                yield 42;\n                yield 42; //Unreachable\n            }\n            default -> 0;\n        };\n        i = switch (z) {\n            case 0:\n                System.out.println(\"0\");\n                yield 42;\n                System.out.println(\"1\");    //Unreachable\n            default : yield 42;\n        };\n        i = switch (z) {\n            case 0 -> 42;\n            default -> {\n                yield 42;\n                System.out.println(\"Unreachable\"); //Unreachable\n            }\n        };\n        i = switch (z) {\n            case 0: yield 42;\n            default:\n                System.out.println(\"0\");\n                yield 42;\n                System.out.println(\"1\");    //Unreachable\n        };\n        i = switch (z) {\n            case 0:\n            default:\n                System.out.println(\"0\");\n                yield 42;\n                System.out.println(\"1\");    //Unreachable\n        };\n    }\n\n\n}\n");
        checkCompile(true, "ExpressionSwitchUnreachable.out", "-XDrawDiagnostics", "ExpressionSwitchUnreachable.java");
    }
}
