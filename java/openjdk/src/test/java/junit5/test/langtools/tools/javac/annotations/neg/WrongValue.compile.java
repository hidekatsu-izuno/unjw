// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/WrongValue.java
class Compilecdbe83237f09Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("WrongValue.out",
                "WrongValue.java:25:5: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: TestM3, TestM2)\n1 error\n");
        fixture("WrongValue.java",
                "\n\n\n\n\n\n\n\n\n@interface TestM2 {\n    String message() default \"MyMessage\";\n    Class myClass() default Integer.class;\n}\n\n@interface TestM3 {\n    String message() default \"MyMessage\";\n    Class myClass() default Integer.class;\n\n}\n\n@interface X {\n    TestM2 value();\n}\n\n@X(@TestM3())\nclass Foo {\n}\n");
        checkCompile(true, "WrongValue.out", "-XDrawDiagnostics", "WrongValue.java");
    }
}
