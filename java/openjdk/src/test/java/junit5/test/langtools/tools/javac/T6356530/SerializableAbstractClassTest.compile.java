// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6356530/SerializableAbstractClassTest.java
class Compile789abf5ef372Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T6356530");
        fixture("SerializableAbstractClassTest.out",
                "SerializableAbstractClassTest.java:8:10: compiler.warn.missing.SVUID: SerializableAbstractClassTest\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("SerializableAbstractClassTest.java",
                "\n\n\n\n\n\n\nabstract class SerializableAbstractClassTest implements java.io.Serializable {\n    // no serialVersionUID; error\n    abstract void m2();\n\n    static abstract class AWithUID implements java.io.Serializable {\n        private static final long serialVersionUID = 0;\n        void m(){}\n    }\n\n    interface I extends java.io.Serializable {\n        // no need for serialVersionUID\n    }\n\n    interface IDefault extends java.io.Serializable {\n        // no need for serialVersionUID\n        default int m() { return 1; }\n    }\n\n    interface IUID extends java.io.Serializable {\n        // no need for serialVersionUID, but not wrong\n        static final long serialVersionUID = 0;\n    }\n}\n");
        checkCompile(true, "SerializableAbstractClassTest.out", "-XDrawDiagnostics", "-Werror", "-Xlint:serial", "SerializableAbstractClassTest.java");
    }
}
