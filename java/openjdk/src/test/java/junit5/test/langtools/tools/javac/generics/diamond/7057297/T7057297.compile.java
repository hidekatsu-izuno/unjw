// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/7057297/T7057297.java
class Compilebb9e9c989ebbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/7057297");
        fixture("T7057297.out",
                "T7057297.java:14:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:15:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:16:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:18:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:19:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:20:41: compiler.err.cannot.create.array.with.diamond\nT7057297.java:22:69: compiler.err.cannot.create.array.with.diamond\nT7057297.java:23:69: compiler.err.cannot.create.array.with.diamond\nT7057297.java:24:69: compiler.err.cannot.create.array.with.diamond\nT7057297.java:26:69: compiler.err.cannot.create.array.with.diamond\nT7057297.java:27:69: compiler.err.cannot.create.array.with.diamond\nT7057297.java:28:69: compiler.err.cannot.create.array.with.diamond\n12 errors\n");
        fixture("T7057297.java",
                "\n\n\n\n\n\n\n\n\nclass T7205797<X> {\n\n    class Inner<Y> {}\n\n    T7205797<String>[] o1 = new T7205797<>[1]; //error\n    T7205797<String>[] o2 = new T7205797<>[1][1]; //error\n    T7205797<String>[] o3 = new T7205797<>[1][1][1]; //error\n\n    T7205797<String>[] o4 = new T7205797<>[] { }; //error\n    T7205797<String>[] o5 = new T7205797<>[][] { }; //error\n    T7205797<String>[] o6 = new T7205797<>[][][] { }; //error\n\n    T7205797<String>.Inner<String>[] o1 = new T7205797<String>.Inner<>[1]; //error\n    T7205797<String>.Inner<String>[] o2 = new T7205797<String>.Inner<>[1][1]; //error\n    T7205797<String>.Inner<String>[] o3 = new T7205797<String>.Inner<>[1][1][1]; //error\n\n    T7205797<String>.Inner<String>[] o4 = new T7205797<String>.Inner<>[] { }; //error\n    T7205797<String>.Inner<String>[] o5 = new T7205797<String>.Inner<>[][] { }; //error\n    T7205797<String>.Inner<String>[] o6 = new T7205797<String>.Inner<>[][][] { }; //error\n}\n");
        checkCompile(true, "T7057297.out", "T7057297.java", "-XDrawDiagnostics");
    }
}
