// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DefAssignAfterTry2.java
class Compile1512d4e6faadTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DefAssignAfterTry2.out",
                "DefAssignAfterTry2.java:32:28: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("DefAssignAfterTry2.java",
                "\n\n\n\n\n\n\n\n\nclass E1 extends Exception {}\nclass E2 extends Exception {}\n\npublic class DefAssignAfterTry2 {\n    public static void meth() {\n        boolean t = true;\n        E1 se1 = new E1();\n        E2 se2 = new E2();\n        int i;\n        try {\n            if (t) {\n                i = 0;\n                throw se1;\n            } else {\n                throw se2;\n            }\n        } catch (E1 e) {\n        } catch (E2 e) {\n            i = 0;\n        }\n        // the following line should result in a compile-time error\n        // variable i may not have been initialized\n        System.out.println(i);\n        System.out.println(\"Error : there should be compile-time errors\");\n    }\n}\n");
        checkCompile(true, "DefAssignAfterTry2.out", "-XDrawDiagnostics", "DefAssignAfterTry2.java");
    }
}
