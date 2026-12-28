// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8023545/MisleadingErrorMsgDiamondPlusPrivateCtorTest.java
class Compile0c096c750e5eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8023545");
        fixture("MisleadingErrorMsgDiamondPlusPrivateCtorTest.out",
                "MisleadingErrorMsgDiamondPlusPrivateCtorTest.java:10:31: compiler.err.report.access: <E>MyClass(), private, MyClass\n1 error\n");
        fixture("MisleadingErrorMsgDiamondPlusPrivateCtorTest.java",
                "\n\n\n\n\n\n\npublic class MisleadingErrorMsgDiamondPlusPrivateCtorTest {\n    public void foo() {\n        MyClass<Object> foo = new MyClass<>();\n    }\n}\n\nclass MyClass<E> {\n    private MyClass() {}\n}\n");
        checkCompile(true, "MisleadingErrorMsgDiamondPlusPrivateCtorTest.out", "-XDrawDiagnostics", "MisleadingErrorMsgDiamondPlusPrivateCtorTest.java");
    }
}
