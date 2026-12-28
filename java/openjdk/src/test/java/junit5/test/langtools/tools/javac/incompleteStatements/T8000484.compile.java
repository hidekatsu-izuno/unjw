// OpenJDK 25 compiler fixture: test/langtools/tools/javac/incompleteStatements/T8000484.java
class Compile0ead34b3b303Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/incompleteStatements");
        fixture("T8000484.out",
                "T8000484.java:10:9: compiler.err.catch.without.try\nT8000484.java:11:9: compiler.err.else.without.if\nT8000484.java:12:9: compiler.err.finally.without.try\nT8000484.java:13:30: compiler.err.catch.without.try\nT8000484.java:13:9: compiler.err.catch.without.try\nT8000484.java:14:14: compiler.err.else.without.if\nT8000484.java:14:9: compiler.err.else.without.if\nT8000484.java:15:17: compiler.err.finally.without.try\nT8000484.java:15:9: compiler.err.finally.without.try\n9 errors\n");
        fixture("T8000484.java",
                "\n\n\n\n\n\n\npublic class T8000484 {\n    void m() {\n        catch (Exception e){}\n        else{}\n        finally{}\n        catch (Exception e) {catch (Exception e){}}\n        else{else{}}\n        finally{finally{}}\n    }\n}\n");
        checkCompile(true, "T8000484.out", "-XDrawDiagnostics", "T8000484.java");
    }
}
