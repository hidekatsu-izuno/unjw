// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6227936/Orig.java
class Compile6631b89dd7d4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6227936");
        fixture("Orig.out",
                "Orig.java:27:26: compiler.err.cant.resolve.location.args: kindname.method, someMethod, , , (compiler.misc.location: kindname.class, GenericTest.C, null)\n1 error\n");
        fixture("Orig.java",
                "\n\n\n\n\n\n\nclass GenericTest {\n    static class A<T extends B> {\n        T myB;\n        A(T myB) {this.myB = myB;}\n        T getB() {return myB;}\n    }\n    static class B<T extends C> {\n        T myC;\n        B(T myB) {this.myC = myC;}\n        T getC() {return myC;}\n    }\n    static class C {\n        C() {}\n    }\n\n    static class A1<T extends B1> extends A<T> {\n        A1(T myB) {super(myB);}\n        public void testMethod() {\n            // This next line fails, but should work\n            getB().getC().someMethod();\n            ((C1)getB().getC()).someMethod();\n        }\n    }\n    static class B1<T extends C1> extends B<T> {\n        B1(T myC) {super(myC);}\n    }\n    static class C1 extends C {\n        public void someMethod() {}\n    }\n}\n");
        checkCompile(true, "Orig.out", "-XDrawDiagnostics", "Orig.java");
    }
}
