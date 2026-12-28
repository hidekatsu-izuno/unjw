// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6680106/T6680106.java
class Compilea0251e09cb12Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6680106");
        fixture("T6680106.out",
                "T6680106.java:11:25: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\nT6680106.java:12:25: compiler.err.type.found.req: S[], (compiler.misc.type.req.class)\nT6680106.java:12:40: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\nT6680106.java:13:25: compiler.err.type.found.req: S[], (compiler.misc.type.req.class)\nT6680106.java:13:40: compiler.err.type.found.req: U[], (compiler.misc.type.req.class)\nT6680106.java:13:55: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\nT6680106.java:14:30: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\nT6680106.java:15:30: compiler.err.type.found.req: S[], (compiler.misc.type.req.class)\nT6680106.java:15:50: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\nT6680106.java:16:30: compiler.err.type.found.req: S[], (compiler.misc.type.req.class)\nT6680106.java:16:50: compiler.err.type.found.req: U[], (compiler.misc.type.req.class)\nT6680106.java:16:70: compiler.err.type.found.req: T[], (compiler.misc.type.req.class)\n12 errors\n");
        fixture("T6680106.java",
                "\n\n\n\n\n\n\n\nclass T6680106 {\n    class A0 {}\n    class A1<T extends T[]> {}\n    class A2<T extends S[], S extends T[]> {}\n    class A3<T extends S[], S extends U[], U extends T[]> {}\n    class A5<T extends A0 & T[]> {}\n    class A6<T extends A0 & S[], S extends A0 & T[]> {}\n    class A7<T extends A0 & S[], S extends A0 & U[], U extends A0 & T[]> {}\n}\n");
        checkCompile(true, "T6680106.out", "-XDrawDiagnostics", "T6680106.java");
    }
}
