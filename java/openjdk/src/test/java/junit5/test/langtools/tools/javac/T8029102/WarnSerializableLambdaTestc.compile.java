// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8029102/WarnSerializableLambdaTestc.java
class Compileeade885b8be0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8029102");
        fixture("WarnSerializableLambdaTestc.java",
                "\n\n\n\n\n\n\n\nimport javax.tools.SimpleJavaFileObject;\nimport java.io.Serializable;\n\npublic class WarnSerializableLambdaTestc {\n    public interface SerializableIntf<T> extends Serializable {\n        String get(T o);\n    }\n\n    private void dontWarn() {\n        SerializableIntf<SimpleJavaFileObject> s = SimpleJavaFileObject::getName;\n    }\n}\n");
        checkCompile(false, null, "-Xlint:serial", "-Werror", "WarnSerializableLambdaTestc.java");
    }
}
