// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/ImproperSerialPF.java
class Compilee930cc09b659Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("ImproperSerialPF.out",
                "ImproperSerialPF.java:17:75: compiler.warn.SPF.null.init\nImproperSerialPF.java:12:32: compiler.warn.improper.SPF\nImproperSerialPF.java:12:32: compiler.warn.OSF.array.SPF\n3 warnings\n");
        fixture("ImproperSerialPF.java",
                "\n\n\n\n\n\nimport java.io.*;\n\nclass ImproperSerialPF implements Serializable {\n    // Proper declaration of serialPersistentFields is:\n    // private static final ObjectStreamField[] serialPersistentFields = ...\n    public /*instance*/ Object serialPersistentFields = Boolean.TRUE;\n\n    private static final long serialVersionUID = 42;\n\n    static class LiteralNullSPF implements Serializable {\n        private static final ObjectStreamField[] serialPersistentFields = null;\n\n        private static final long serialVersionUID = 42;\n    }\n\n    // Casting obscures the simple syntactic null-check\n    static class CastedNullSPF implements Serializable {\n        private static final ObjectStreamField[] serialPersistentFields =\n            (ObjectStreamField[])null;\n\n        private static final long serialVersionUID = 42;\n    }\n\n    // Conditional obscures the simple syntactic null-check too\n    static class ConditionalNullSPF implements Serializable {\n        private static final ObjectStreamField[] serialPersistentFields =\n            (true ? null : null);\n\n        private static final long serialVersionUID = 42;\n    }\n}\n");
        checkCompile(false, "ImproperSerialPF.out", "-XDrawDiagnostics", "-Xlint:serial", "ImproperSerialPF.java");
    }
}
