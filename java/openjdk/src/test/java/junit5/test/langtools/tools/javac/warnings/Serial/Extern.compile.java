// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/Extern.java
class Compile27e68daeb044Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("Extern.out",
                "Extern.java:10:1: compiler.warn.externalizable.missing.public.no.arg.ctor\nExtern.java:17:46: compiler.warn.ineffectual.serial.field.externalizable\nExtern.java:28:18: compiler.warn.ineffectual.serial.method.externalizable: readObject\nExtern.java:34:18: compiler.warn.ineffectual.serial.method.externalizable: writeObject\nExtern.java:39:18: compiler.warn.ineffectual.serial.method.externalizable: readObjectNoData\n5 warnings\n");
        fixture("Extern.java",
                "\n\n\n\n\n\n\nimport java.io.*;\n\nclass Extern implements Externalizable {\n    private static final long serialVersionUID = 42;\n\n    // No-arg constructor on an Externalizable class must be public\n    protected Extern() {}\n\n    // ineffectual\n    private static final ObjectStreamField[] serialPersistentFields = {};\n\n    public void writeExternal(ObjectOutput out) throws IOException {\n        return;\n    }\n\n    public void readExternal(ObjectInput in) throws IOException, ClassNotFoundException {\n        return;\n    }\n\n    // ineffectual\n    private void readObject(ObjectInputStream stream)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    // ineffectual\n    private void writeObject(ObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    // ineffectual\n    private void readObjectNoData() throws ObjectStreamException {\n        return;\n    }\n\n    // (possibly) effective\n    private Object writeReplace() throws ObjectStreamException {\n        return null;\n    }\n\n    // (possibly) effective\n    private Object readResolve() throws ObjectStreamException {\n        return null;\n    }\n}\n");
        fixture("empty.out",
                "");
        checkCompile(false, "Extern.out", "-XDrawDiagnostics", "-Xlint:serial", "Extern.java");
        checkCompile(false, "empty.out", "-XDrawDiagnostics", "Extern.java");
    }
}
