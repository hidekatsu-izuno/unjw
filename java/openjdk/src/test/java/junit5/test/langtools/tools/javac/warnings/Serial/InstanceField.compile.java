// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/InstanceField.java
class Compile140c2307ef25Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("InstanceField.out",
                "InstanceField.java:16:20: compiler.warn.non.serializable.instance.field\nInstanceField.java:18:22: compiler.warn.non.serializable.instance.field.array: java.lang.Object\nInstanceField.java:20:24: compiler.warn.non.serializable.instance.field.array: java.lang.Thread\n3 warnings\n");
        fixture("InstanceField.java",
                "\n\n\n\n\n\nimport java.io.*;\n\nclass IntanceField implements Serializable {\n    private static final long serialVersionUID = 42;\n\n    // Non-transient instance fields in a serializable class w/o\n    // serialPersistentFields defined should get warnings if the type\n    // of the field cannot be serialized.\n\n    private Object foo;\n\n    private Object[] foos;\n\n    private Thread[][] ArrayOfArrayOfThreads;\n\n    // No warnings\n\n    private static Object bar;\n\n    private static Object[] bars;\n\n    private int baz;\n\n    private double[] quux;\n\n    static class NestedInstance implements Serializable {\n        private static final long serialVersionUID = 24;\n\n        // Should disable instance field warnings\n        private static final ObjectStreamField[] serialPersistentFields = {};\n\n        private Object foo;\n    }\n}\n");
        checkCompile(false, "InstanceField.out", "-XDrawDiagnostics", "-Xlint:serial", "InstanceField.java");
    }
}
