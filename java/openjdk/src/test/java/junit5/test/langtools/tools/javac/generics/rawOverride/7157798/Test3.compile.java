// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/7157798/Test3.java
class Compilea7f905ed3368Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride/7157798");
        fixture("Test3.out",
                "Test3.java:14:1: compiler.err.types.incompatible: B, A, (compiler.misc.incompatible.diff.ret: m, )\nTest3.java:19:1: compiler.err.types.incompatible: D, C, (compiler.misc.incompatible.diff.ret: m, )\nTest3.java:27:1: compiler.err.types.incompatible: E<T>, B, (compiler.misc.incompatible.diff.ret: m, )\nTest3.java:33:1: compiler.err.types.incompatible: F<V>, E<U>, (compiler.misc.incompatible.diff.ret: m, )\nTest3.java:37:1: compiler.err.types.incompatible: F<V>, E<U>, (compiler.misc.incompatible.diff.ret: m, )\n5 errors\n");
        fixture("Test3.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.io.Serializable;\n\ninterface A { int m(); }\ninterface B { Integer m(); }\n\ninterface AB extends A, B {} //error\n\ninterface C { List<Integer> m(); }\ninterface D { List<Number> m(); }\n\ninterface CD extends C, D {} //error\n\ninterface E<T> { T m(); }\ninterface F<T> { T m(); }\ninterface G { Serializable m(); }\n\ninterface BE extends B, E<Number> {} //ok, covariant return\n\ninterface BE2<T> extends B, E<T> {} //error\n\ninterface EF<T> extends E<T>, F<T> {} //ok\n\ninterface EF2<U, V extends U> extends E<U>, F<V> {} //ok, covariant return\n\ninterface EF3<U, V> extends E<U>, F<V> {} //error\n\ninterface EG<T extends Number> extends E<T>, G {} //ok\n\ninterface EFG<U extends Serializable, V extends Serializable> extends E<U>, F<V>, G {} //error\n");
        checkCompile(true, "Test3.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "Test3.java");
    }
}
