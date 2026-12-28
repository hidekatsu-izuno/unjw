// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6219964/T6219964.java
class Compileaa8c8aa9e32dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6219964");
        fixture("T6219964.java",
                "\n\n\n\n\n\n\npublic class T6219964 {\n    interface I { }\n    void foo() {\n        new Object() {\n            I bar() {\n                return (I)this;\n            }\n        };\n    }\n}\n");
        checkCompile(false, null, "T6219964.java");
    }
}
