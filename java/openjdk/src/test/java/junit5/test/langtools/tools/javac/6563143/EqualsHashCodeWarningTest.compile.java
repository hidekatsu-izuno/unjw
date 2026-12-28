// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6563143/EqualsHashCodeWarningTest.java
class Compilef6c15a50755dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6563143");
        fixture("EqualsHashCodeWarningTest.out",
                "EqualsHashCodeWarningTest.java:52:1: compiler.warn.override.equals.but.not.hashcode: DoWarnMe\n1 warning\n");
        fixture("EqualsHashCodeWarningTest.java",
                "\n\n\n\n\n\n\n\n\n\nimport java.util.Comparator;\n\npublic class EqualsHashCodeWarningTest {\n    @Override\n    public boolean equals(Object o) {\n        return o == this;\n    }\n\n    @Override\n    public int hashCode() {\n        return 0;\n    }\n\n    public Comparator m() {\n        return new Comparator() {\n            @Override\n            public boolean equals(Object o) {return true;}\n\n            @Override\n            public int compare(Object o1, Object o2) {\n                return 0;\n            }\n        };\n    }\n}\n\nclass SubClass extends EqualsHashCodeWarningTest {\n    @Override\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n\n@SuppressWarnings(\"overrides\")\nclass DontWarnMe {\n    @Override\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n\nclass DoWarnMe {\n    @Override\n    public boolean equals(Object o) {\n        return o == this;\n    }\n}\n\nabstract class IamAbstractGetMeOutOfHere {\n    public boolean equals(Object o){return true;}\n}\n\ninterface I {\n    public boolean equals(Object o);\n}\n\nenum E {\n    A, B\n}\n\n@interface anno {}\n");
        checkCompile(false, "EqualsHashCodeWarningTest.out", "-Xlint:overrides", "-XDrawDiagnostics", "EqualsHashCodeWarningTest.java");
    }
}
