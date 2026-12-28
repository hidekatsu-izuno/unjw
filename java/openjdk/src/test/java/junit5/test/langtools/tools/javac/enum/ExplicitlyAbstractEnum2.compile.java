// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/ExplicitlyAbstractEnum2.java
class Compile56b950ec294fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("ExplicitlyAbstractEnum2.out",
                "ExplicitlyAbstractEnum2.java:9:10: compiler.err.mod.not.allowed.here: abstract\n1 error\n");
        fixture("ExplicitlyAbstractEnum2.java",
                "\n\n\n\n\n\n\n\nabstract enum ExplicitlyAbstractEnum2 {\n    FE {\n        void foo() {return;}\n    };\n\n    abstract void foo();\n}\n");
        checkCompile(true, "ExplicitlyAbstractEnum2.out", "-XDrawDiagnostics", "ExplicitlyAbstractEnum2.java");
    }
}
