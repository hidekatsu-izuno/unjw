// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/SerialMethodMods.java
class Compile30d620b86edbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("SerialMethodMods.out",
                "SerialMethodMods.java:13:10: compiler.warn.serial.method.not.private: writeObject\nSerialMethodMods.java:18:17: compiler.warn.serial.method.not.private: readObject\nSerialMethodMods.java:24:25: compiler.warn.serial.method.static: readObjectNoData\nSerialMethodMods.java:27:28: compiler.warn.serial.concrete.instance.method: writeReplace\nSerialMethodMods.java:30:26: compiler.warn.serial.concrete.instance.method: readResolve\n5 warnings\n");
        fixture("SerialMethodMods.java",
                "\n\n\n\n\n\nimport java.io.*;\n\nabstract class SerialMethodMods implements Serializable {\n    private static final long serialVersionUID = 42;\n\n    // Should be private\n    void writeObject(ObjectOutputStream stream) throws IOException {\n        stream.defaultWriteObject();\n    }\n\n    // Should be private\n    public void readObject(ObjectInputStream stream)\n        throws IOException, ClassNotFoundException {\n        stream.defaultReadObject();\n    }\n\n    // Should be concrete instance method\n    private static void readObjectNoData() throws ObjectStreamException {}\n\n    // Should be concrete instance method\n    public abstract Object writeReplace() throws ObjectStreamException;\n\n    // Should be concrete instance method\n    public static Object readResolve() throws ObjectStreamException {\n        return null;\n    }\n}\n");
        checkCompile(false, "SerialMethodMods.out", "-XDrawDiagnostics", "-Xlint:serial", "SerialMethodMods.java");
    }
}
