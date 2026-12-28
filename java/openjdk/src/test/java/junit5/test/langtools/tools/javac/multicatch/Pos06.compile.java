// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Pos06.java
class Compile73f1fbd810c7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Pos06.java",
                "\n\n\n\n\n\n\n\n\n\nclass Pos06 {\n    static class A extends Exception {}\n    static class B extends Exception {}\n\n    void m() {\n        try {\n            if (true) {\n                throw new A();\n            }\n            else {\n                throw new B();\n            }\n        } catch (A | B ex) {\n            System.out.println(ex);\n        }\n    }\n}\n");
        checkCompile(false, null, "Pos06.java");
    }
}
