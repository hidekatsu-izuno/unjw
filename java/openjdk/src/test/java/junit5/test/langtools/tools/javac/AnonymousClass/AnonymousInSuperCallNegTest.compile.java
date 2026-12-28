// OpenJDK 25 compiler fixture: test/langtools/tools/javac/AnonymousClass/AnonymousInSuperCallNegTest.java
class Compile7077f41839daTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/AnonymousClass");
        fixture("AnonymousInSuperCallNegTest.out",
                "AnonymousInSuperCallNegTest.java:23:49: compiler.err.cant.ref.before.ctor.called: x\n1 error\n");
        fixture("AnonymousInSuperCallNegTest.java",
                "\n\n\n\n\n\n\npublic class AnonymousInSuperCallNegTest {\n\n    static class Base {\n        Base(Object o) {}\n    }\n\n    static class Outer {\n        class Inner {}\n    }\n\n    public static class JavacBug extends Base {\n        int x;\n        JavacBug() {\n            super(new Outer().new Inner() {\n                void foo() {\n                    System.out.println(\"x = \" + x);\n                }\n            }); }\n    }\n}\n");
        checkCompile(true, "AnonymousInSuperCallNegTest.out", "-XDrawDiagnostics", "AnonymousInSuperCallNegTest.java");
    }
}
