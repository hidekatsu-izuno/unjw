// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8074381/T8074381b.java
class Compilec4f23421732aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8074381");
        fixture("T8074381b.out",
                "T8074381b.java:14:16: compiler.err.cant.apply.symbol: kindname.constructor, Invocation, T8074381b.ThrowingConsumer, @31, kindname.class, T8074381b.Invocation<T>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.no.suitable.functional.intf.inst: T8074381b.ThrowingConsumer))\n1 error\n");
        fixture("T8074381b.java",
                "\n\n\n\n\n\nimport java.util.function.BiConsumer;\nimport java.util.function.Consumer;\n\nclass T8074381b {\n\n    @SuppressWarnings(\"unchecked\")\n    public Invocation resolve(Handler handler) {\n        return new Invocation((t) -> handler.handle((String) t));\n    }\n\n    public static class Handler {\n        public void handle(String s) {\n            System.out.println(s);\n        }\n    }\n\n    public static class Invocation<T> {\n        public final ThrowingConsumer<T> consumer;\n\n        public Invocation(final ThrowingConsumer<T> consumer) {\n            this.consumer = consumer;\n        }\n    }\n\n    @FunctionalInterface\n    public interface ThrowingConsumer<T> extends BiConsumer<T,Consumer<Throwable>> {\n        @Override\n        default void accept(final T elem, final Consumer<Throwable> errorHandler) {\n            try {\n                acceptThrows(elem);\n            } catch (final Throwable e) {\n                errorHandler.accept(e);\n            }\n        }\n\n        void acceptThrows(T elem) throws Throwable;\n    }\n}\n");
        checkCompile(true, "T8074381b.out", "-XDrawDiagnostics", "T8074381b.java");
    }
}
