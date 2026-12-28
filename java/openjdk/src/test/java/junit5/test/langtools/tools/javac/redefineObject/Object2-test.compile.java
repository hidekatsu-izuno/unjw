// OpenJDK 25 compiler fixture: test/langtools/tools/javac/redefineObject/Object2-test.java
class Compileee5113ab30e8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/redefineObject");
        fixture("Object2.out",
                "Object2.java:7:25: compiler.err.cyclic.inheritance: java.lang.Cloneable\n1 error\n");
        fixture("java/lang/Object2.java",
                "/*\n * /nodynamiccopyright/\n * See ../Object2-test.java\n */\n\npackage java.lang;\nclass Object implements Cloneable {\n    public final native Class getClass();\n    public native int hashCode();\n    public native boolean equals(Object obj);\n    public native Object clone() throws CloneNotSupportedException;\n    public native String toString();\n    public final native void notify();\n    public final native void notifyAll();\n    public final native void wait(long timeout) throws InterruptedException;\n    public native final void wait(long timeout, int nanos) throws InterruptedException;\n    public native final void wait() throws InterruptedException;\n    protected void finalize() throws Throwable { }\n}\n");
        checkCompile(true, "Object2.out", "-XDrawDiagnostics", "java/lang/Object2.java");
    }
}
