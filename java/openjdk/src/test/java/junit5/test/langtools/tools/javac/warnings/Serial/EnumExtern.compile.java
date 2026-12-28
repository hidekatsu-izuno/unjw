// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/EnumExtern.java
class Compile9a767e957c34Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("EnumExtern.out",
                "EnumExtern.java:16:31: compiler.warn.ineffectual.serial.field.enum: serialVersionUID\nEnumExtern.java:17:46: compiler.warn.ineffectual.serial.field.enum: serialPersistentFields\nEnumExtern.java:19:18: compiler.warn.ineffectual.serial.method.enum: writeObject\nEnumExtern.java:23:20: compiler.warn.ineffectual.serial.method.enum: writeReplace\nEnumExtern.java:27:18: compiler.warn.ineffectual.serial.method.enum: readObject\nEnumExtern.java:32:18: compiler.warn.ineffectual.serial.method.enum: readObjectNoData\nEnumExtern.java:36:20: compiler.warn.ineffectual.serial.method.enum: readResolve\nEnumExtern.java:42:17: compiler.warn.ineffectual.extern.method.enum: writeExternal\nEnumExtern.java:47:17: compiler.warn.ineffectual.extern.method.enum: readExternal\n9 warnings\n");
        fixture("EnumExtern.java",
                "\n\n\n\n\n\n\nimport java.io.*;\n\nenum EnumExtern implements Externalizable {\n    INSTANCE;\n\n    // Verify a warning is generated in an enum class for each of the\n    // distinguished serial fields and methods as well as extern methods.\n\n    private static final long serialVersionUID = 42;\n    private static final ObjectStreamField[] serialPersistentFields = {};\n\n    private void writeObject(ObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    private Object writeReplace() throws ObjectStreamException {\n        return null;\n    }\n\n    private void readObject(ObjectInputStream stream)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    private void readObjectNoData() throws ObjectStreamException {\n        return;\n    }\n\n    private Object readResolve() throws ObjectStreamException {\n        return null;\n    }\n\n    // ineffective Externalizable methods\n    @Override\n    public void writeExternal(ObjectOutput oo) {\n        ;\n    }\n\n    @Override\n    public void readExternal(ObjectInput oi) {\n        ;\n    }\n\n    // _Not_ Externalizable methods; shouldn't generate a warning\n    public void writeExternal() {\n        ;\n    }\n\n    public void readExternal() {\n        ;\n    }\n}\n");
        fixture("empty.out",
                "");
        checkCompile(false, "EnumExtern.out", "-XDrawDiagnostics", "-Xlint:serial", "EnumExtern.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "EnumExtern.java");
    }
}
