// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/Serial.java
class Compile49ac821e8239Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("Serial.out",
                "Serial.java:12:12: compiler.warn.missing.SVUID: Serial.Inner\nSerial.java:10:1: compiler.warn.missing.SVUID: Serial\nSerial.java:51:12: compiler.warn.missing.SVUID: Serial3.Inner\nSerial.java:49:1: compiler.warn.missing.SVUID: Serial3\n4 warnings\n");
        fixture("Serial.java",
                "\n\n\n\n\n\nimport java.io.Serializable;\n\n// control: this class should generate warnings\nclass Serial implements Serializable\n{\n    static class Inner implements Serializable\n    {\n    }\n\n    @SuppressWarnings(\"serial\")\n    void m() {\n        class Inner implements Serializable\n        {\n        }\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"serial\")\nclass Serial1 implements Serializable\n{\n    static class Inner implements Serializable\n    {\n    }\n}\n\nclass Serial2\n{\n    @SuppressWarnings(\"serial\")\n    static class Inner implements Serializable\n    {\n    }\n\n    @SuppressWarnings(\"serial\")\n    void m() {\n        class Inner implements Serializable\n        {\n        }\n    }\n}\n\n// this class should produce warnings because @SuppressWarnings should not be inherited\nclass Serial3 extends Serial1\n{\n    static class Inner implements Serializable\n    {\n    }\n}\n");
        checkCompile(false, "Serial.out", "-XDrawDiagnostics", "-Xlint:all", "Serial.java");
    }
}
