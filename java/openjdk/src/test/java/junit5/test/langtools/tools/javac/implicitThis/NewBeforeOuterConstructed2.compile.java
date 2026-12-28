// OpenJDK 25 compiler fixture: test/langtools/tools/javac/implicitThis/NewBeforeOuterConstructed2.java
class Compilee51483029104Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/implicitThis");
        fixture("NewBeforeOuterConstructed2.out",
                "NewBeforeOuterConstructed2.java:20:35: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("NewBeforeOuterConstructed2.java",
                "\n\n\n\n\n\n\n\npublic class NewBeforeOuterConstructed2 {\n    NewBeforeOuterConstructed2(Object o) {}\n    class Middle extends NewBeforeOuterConstructed2 {\n        Middle(int i) {\n            super(null);\n        }\n        Middle() {\n            // The 'new' below is illegal, as the outer\n            // constructor has not been called when the\n            // implicit reference to 'this' is evaluated\n            // during the new instance expression.\n            super(/*Middle.this.*/new Middle(1));\n        }\n        class Inner {}\n        void f() {\n            System.out.println(\"ok\");\n        }\n    }\n}\n");
        checkCompile(true, "NewBeforeOuterConstructed2.out", "-XDrawDiagnostics", "NewBeforeOuterConstructed2.java");
    }
}
