// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg13.java
class Compile0e192a7d6634Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg13.out",
                "Neg13.java:7:30: compiler.err.mod.not.allowed.here: protected\nNeg13.java:9:28: compiler.err.mod.not.allowed.here: protected\nNeg13.java:8:21: compiler.err.default.overrides.object.member: equals, kindname.interface, Neg13\nNeg13.java:10:22: compiler.err.override.meth: (compiler.misc.cant.override: getClass(), Neg13, getClass(), java.lang.Object), final\nNeg13.java:11:17: compiler.err.default.overrides.object.member: hashCode, kindname.interface, Neg13\nNeg13.java:12:18: compiler.err.override.meth: (compiler.misc.cant.override: notify(), Neg13, notify(), java.lang.Object), final\nNeg13.java:13:18: compiler.err.override.meth: (compiler.misc.cant.override: notifyAll(), Neg13, notifyAll(), java.lang.Object), final\nNeg13.java:14:20: compiler.err.default.overrides.object.member: toString, kindname.interface, Neg13\nNeg13.java:15:18: compiler.err.override.meth: (compiler.misc.cant.override: wait(), Neg13, wait(), java.lang.Object), final\nNeg13.java:16:18: compiler.err.override.meth: (compiler.misc.cant.override: wait(long), Neg13, wait(long), java.lang.Object), final\nNeg13.java:17:18: compiler.err.override.meth: (compiler.misc.cant.override: wait(long,int), Neg13, wait(long,int), java.lang.Object), final\n11 errors\n");
        fixture("Neg13.java",
                "\n\n\n\n\ninterface Neg13 {\n    default protected Object clone() { return null; } //protected not allowed here\n    default boolean equals(Object obj) { return false; }\n    default protected void finalize() { } //protected not allowed here\n    default Class<?> getClass() { return null; }\n    default int hashCode() { return 0; }\n    default void notify() { }\n    default void notifyAll() { }\n    default String toString() { return null; }\n    default void wait() { }\n    default void wait(long timeout) { }\n    default void wait(long timeout, int nanos) { }\n}\n");
        checkCompile(true, "Neg13.out", "-XDrawDiagnostics", "Neg13.java");
    }
}
