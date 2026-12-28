// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InterfaceMemberClassModifiers.java
class Compilebc0334984479Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InterfaceMemberClassModifiers.out",
                "InterfaceMemberClassModifiers.java:28: illegal combination of modifiers: public and protected\n    protected class SomeClass3 implements InterfaceMemberClassModifiers {       // illegal\n              ^\nInterfaceMemberClassModifiers.java:34: illegal combination of modifiers: public and private\n    private class SomeClass4 implements InterfaceMemberClassModifiers {         // illegal\n            ^\n2 errors\n");
        fixture("InterfaceMemberClassModifiers.java",
                "\n\n\n\n\n\n\n\n\npublic interface InterfaceMemberClassModifiers {\n\n    Object nullWriter = null;\n\n    class SomeClass1 implements InterfaceMemberClassModifiers {                 // OK\n        public Object getOut() {\n            return nullWriter;\n        }\n    }\n\n    public class SomeClass2 implements InterfaceMemberClassModifiers {          // OK\n        public Object getOut() {\n            return nullWriter;\n        }\n    }\n\n    // Compiler used to crash on these!  (after reporting error)\n\n    protected class SomeClass3 implements InterfaceMemberClassModifiers {       // illegal\n        public Object getOut() {\n            return nullWriter;\n        }\n    }\n\n    private class SomeClass4 implements InterfaceMemberClassModifiers {         // illegal\n        public Object getOut() {\n            return nullWriter;\n        }\n    }\n\n}\n");
        checkCompile(true, "InterfaceMemberClassModifiers.out", "--diags=layout=%b:%l:%_%m", "InterfaceMemberClassModifiers.java");
    }
}
