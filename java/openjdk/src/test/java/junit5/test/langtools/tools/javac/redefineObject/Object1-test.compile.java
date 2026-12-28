// OpenJDK 25 compiler fixture: test/langtools/tools/javac/redefineObject/Object1-test.java
class Compile08f15330653cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/redefineObject");
        fixture("Object1.out",
                "Object1.java:7:22: compiler.err.cyclic.inheritance: java.lang.Throwable\n1 error\n");
        fixture("java/lang/Object1.java",
                "/*\n * /nodynamiccopyright/\n * See ../Object1-test.java\n */\n\npackage java.lang;\nclass Object extends Throwable {\n    public final native Class getClass();\n    public native int hashCode();\n    public native boolean equals(Object obj);\n    protected native Object clone() throws CloneNotSupportedException;\n    public native String toString();\n    public final native void notify();\n    public final native void notifyAll();\n    public final native void wait(long timeout) throws InterruptedException;\n    public native final void wait(long timeout, int nanos) throws InterruptedException;\n    public native final void wait() throws InterruptedException;\n    protected void finalize() throws Throwable { }\n}\n");
        checkCompile(true, "Object1.out", "-XDrawDiagnostics", "java/lang/Object1.java");
    }
}
