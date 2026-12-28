// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cantReferenceBeforeCtor/CantReferenceBeforeConstructorTest.java
class Compile2f5d03c1969bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cantReferenceBeforeCtor");
        fixture("CantReferenceBeforeConstructorTest.out",
                "CantReferenceBeforeConstructorTest.java:30:13: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("CantReferenceBeforeConstructorTest.java",
                "\n\n\n\n\n\n\npublic class CantReferenceBeforeConstructorTest {\n    // test case I\n    class A extends B {\n        A(int i) {}\n\n        class C extends B {\n            class D extends S {\n                D(float f) {\n                    C.super.ref.super(); // ok\n                }\n            }\n        }\n    }\n\n    class B {\n        B ref;\n        class S {}\n    }\n\n    // test case II\n    class AA extends BB.CC {\n        AA() {\n            this.super();    // error\n        }\n    }\n\n    class BB {\n        class CC extends BB {\n            void m() {\n                BB.this.f();\n            }\n        }\n        void f() {}\n    }\n}\n");
        checkCompile(true, "CantReferenceBeforeConstructorTest.out", "-XDrawDiagnostics", "CantReferenceBeforeConstructorTest.java");
    }
}
