// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/EnumSerial.java
class Compile3b9a709eb538Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("EnumSerial.out",
                "EnumSerial.java:16:31: compiler.warn.ineffectual.serial.field.enum: serialVersionUID\nEnumSerial.java:17:46: compiler.warn.ineffectual.serial.field.enum: serialPersistentFields\nEnumSerial.java:19:18: compiler.warn.ineffectual.serial.method.enum: writeObject\nEnumSerial.java:23:20: compiler.warn.ineffectual.serial.method.enum: writeReplace\nEnumSerial.java:27:18: compiler.warn.ineffectual.serial.method.enum: readObject\nEnumSerial.java:32:18: compiler.warn.ineffectual.serial.method.enum: readObjectNoData\nEnumSerial.java:36:20: compiler.warn.ineffectual.serial.method.enum: readResolve\n7 warnings\n");
        fixture("EnumSerial.java",
                "\n\n\n\n\n\n\nimport java.io.*;\n\nenum EnumSerial implements Serializable {\n    INSTANCE;\n\n    // Verify a warning is generated in an enum class for each of the\n    // distinguished serial fields and methods.\n\n    private static final long serialVersionUID = 42;\n    private static final ObjectStreamField[] serialPersistentFields = {};\n\n    private void writeObject(ObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    private Object writeReplace() throws ObjectStreamException {\n        return null;\n    }\n\n    private void readObject(ObjectInputStream stream)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    private void readObjectNoData() throws ObjectStreamException {\n        return;\n    }\n\n    private Object readResolve() throws ObjectStreamException {\n        return null;\n    }\n}\n");
        fixture("empty.out",
                "");
        checkCompile(false, "EnumSerial.out", "-XDrawDiagnostics", "-Xlint:serial", "EnumSerial.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "EnumSerial.java");
    }
}
