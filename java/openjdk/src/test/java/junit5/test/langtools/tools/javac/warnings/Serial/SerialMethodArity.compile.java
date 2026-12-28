// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/SerialMethodArity.java
class Compile769e8b5b5805Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("SerialMethodArity.out",
                "SerialMethodArity.java:18:18: compiler.warn.serial.method.parameter.type: writeObject, java.io.ObjectOutputStream, SerialMethodMods.CustomObjectOutputStream\nSerialMethodArity.java:23:18: compiler.warn.serial.method.one.arg: readObject, 2\nSerialMethodArity.java:29:39: compiler.warn.serial.method.no.args: readObjectNoData\nSerialMethodArity.java:32:36: compiler.warn.serial.method.no.args: writeReplace\nSerialMethodArity.java:37:38: compiler.warn.serial.method.no.args: readResolve\n5 warnings\n");
        fixture("SerialMethodArity.java",
                "\n\n\n\n\n\nimport java.io.*;\n\nclass SerialMethodMods implements Serializable {\n    private static final long serialVersionUID = 42;\n\n    private static class CustomObjectOutputStream extends ObjectOutputStream {\n        public CustomObjectOutputStream() throws IOException,\n                                                 SecurityException {}\n    }\n\n    // Should have a single parameter of exact type ObjectOutputStream\n    private void writeObject(CustomObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    // Should have a single parameter of exact type ObjectInputStream\n    private void readObject(ObjectInputStream stream, int retries)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    // Should have no arguments\n    private void readObjectNoData(int retries) throws ObjectStreamException {}\n\n    // Should have no arguments\n    public Object writeReplace(int arg0, int arg1) throws ObjectStreamException {\n        return null;\n    }\n\n    // Should have no arguments\n    public Object readResolve(double foo, float bar) throws ObjectStreamException {\n        return null;\n    }\n}\n");
        checkCompile(false, "SerialMethodArity.out", "-XDrawDiagnostics", "-Xlint:serial", "SerialMethodArity.java");
    }
}
