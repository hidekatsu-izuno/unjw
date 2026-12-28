// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/InterfaceFields.java
class Compile5daebdccb2a1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("InterfaceFields.out",
                "InterfaceFields.java:10:29: compiler.warn.long.SVUID: InterfaceFields\nInterfaceFields.java:12:45: compiler.warn.ineffectual.serial.field.interface\n2 warnings\n");
        fixture("InterfaceFields.java",
                "\n\n\n\n\n\nimport java.io.*;\n\ninterface InterfaceFields extends Serializable {\n    public static final int serialVersionUID = 12345;\n\n    public static final ObjectStreamField[] serialPersistentFields = {};\n}\n\n");
        checkCompile(false, "InterfaceFields.out", "-XDrawDiagnostics", "-Xlint:serial", "InterfaceFields.java");
    }
}
