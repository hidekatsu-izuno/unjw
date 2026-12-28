// OpenJDK 25 compiler fixture: test/langtools/tools/javac/serial/SerialWarnAnon.java
class Compilee7d79bbef86eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/serial");
        fixture("SerialWarn.java",
                "\n\n\n\n\n\n\n\n\n\nclass SerialWarn extends Throwable {}\n");
        fixture("SerialWarnAnon.java",
                "\n\n\n\n\n\n\n\n\nclass SerialWarnAnon {\n    interface SerialWarnAnonInterface extends java.io.Serializable { }\n    Object m() {\n        return new SerialWarnAnonInterface() { };\n    }\n}\n");
        checkCompile(false, null, "SerialWarn.java");
        checkCompile(false, null, "-Werror", "-XDrawDiagnostics", "-Xlint:serial", "SerialWarnAnon.java");
    }
}
