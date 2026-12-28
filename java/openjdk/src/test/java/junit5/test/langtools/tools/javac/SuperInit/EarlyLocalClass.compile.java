// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyLocalClass.java
class Compilea6f621d8c6b2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyLocalClass.out",
                "EarlyLocalClass.java:11:32: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("EarlyLocalClass.java",
                "\n\n\n\n\n\npublic class EarlyLocalClass {\n    EarlyLocalClass() {\n        class Local {\n            void foo() {\n                EarlyLocalClass.this.hashCode();    // this should FAIL\n            }\n        }\n        new Local();                                // this is OK\n        super();\n        new Local();                                // this is OK\n    }\n}\n");
        checkCompile(true, "EarlyLocalClass.out", "-XDrawDiagnostics", "EarlyLocalClass.java");
    }
}
