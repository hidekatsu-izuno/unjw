// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/RecordSerial.java
class Compile506b7be9ca93Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("RecordSerial.out",
                "RecordSerial.java:17:46: compiler.warn.ineffectual.serial.field.record\nRecordSerial.java:20:18: compiler.warn.ineffectual.serial.method.record: writeObject\nRecordSerial.java:30:18: compiler.warn.ineffectual.serial.method.record: readObject\nRecordSerial.java:36:18: compiler.warn.ineffectual.serial.method.record: readObjectNoData\n4 warnings\n");
        fixture("RecordSerial.java",
                "\n\n\n\n\n\nimport java.io.*;\n\nrecord RecordSerial(int foo) implements Serializable {\n    // Verify a warning is generated in a record class for each of the\n    // ineffectual serial fields and methods.\n\n    // partially effective\n    private static final long serialVersionUID = 42;\n\n    // ineffectual\n    private static final ObjectStreamField[] serialPersistentFields = {};\n\n    // ineffectual\n    private void writeObject(ObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    // (possibly) effective\n    private Object writeReplace() throws ObjectStreamException {\n        return null;\n    }\n\n    // ineffectual\n    private void readObject(ObjectInputStream stream)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    // ineffectual\n    private void readObjectNoData() throws ObjectStreamException {\n        return;\n    }\n\n    // (possibly) effective\n    private Object readResolve() throws ObjectStreamException {\n        return null;\n    }\n\n    // meaningless Externalizable methods, no warning generated\n    public void writeExternal(ObjectOutput oo) {\n        ;\n    }\n\n    public void readExternal(ObjectInput oi) {\n        ;\n    }\n}\n");
        checkCompile(false, "RecordSerial.out", "-XDrawDiagnostics", "-Xlint:serial", "RecordSerial.java");
    }
}
