// OpenJDK 25 compiler fixture: test/langtools/tools/javac/classreader/8219810/BadMethodFlagsTest.java
class Compilec3816cd485eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/classreader/8219810");
        fixture("BadMethodFlagsTest.out",
                "BadMethodFlagsTest.java:10:13: compiler.err.cant.access: BadMethodFlags, (compiler.misc.bad.class.file.header: BadMethodFlags.class, (compiler.misc.illegal.flag.combo: public protected native, method, my_method()))\n1 error\n");
        fixture("BadMethodFlagsTest.java",
                "\n\n\n\n\n\n\npublic class BadMethodFlagsTest {\n    {\n        new BadMethodFlags().my_method();\n    }\n}\n");
        fixture("BadMethodFlags.jcod", "//\n//  class BadMethodFlags {\n//      protected native int my_method();\n//  }\n//\nclass BadMethodFlags {\n  0xCAFEBABE;\n  0; // minor version\n  63; // version\n  [] { // Constant Pool\n    ; // first element is empty\n    Method #2 #3; // #1\n    class #4; // #2\n    NameAndType #5 #6; // #3\n    Utf8 \"java/lang/Object\"; // #4\n    Utf8 \"<init>\"; // #5\n    Utf8 \"()V\"; // #6\n    class #8; // #7\n    Utf8 \"BadMethodFlags\"; // #8\n    Utf8 \"Code\"; // #9\n    Utf8 \"LineNumberTable\"; // #10\n    Utf8 \"my_method\"; // #11\n    Utf8 \"()I\"; // #12\n    Utf8 \"SourceFile\"; // #13\n    Utf8 \"BadMethodFlags.java\"; // #14\n  } // Constant Pool\n\n  0x0020; // access\n  #7;// this_cpx\n  #2;// super_cpx\n\n  [] { // Interfaces\n  } // Interfaces\n\n  [] { // Fields\n  } // Fields\n\n  [] { // Methods\n    {  // method\n      0x0000; // access\n      #5; // name_index\n      #6; // descriptor_index\n      [] { // Attributes\n        Attr(#9) { // Code\n          1; // max_stack\n          1; // max_locals\n          Bytes[]{\n            0x2AB70001B1;\n          }\n          [] { // Traps\n          } // end Traps\n          [] { // Attributes\n            Attr(#10) { // LineNumberTable\n              [] { // line_number_table\n                0  1;\n              }\n            } // end LineNumberTable\n          } // Attributes\n        } // end Code\n      } // Attributes\n    }\n    ;\n    {  // method\n      0x0105; // access *** SHOULD BE 0x0104 ***\n      #11; // name_index\n      #12; // descriptor_index\n      [] { // Attributes\n      } // Attributes\n    }\n  } // Methods\n\n  [] { // Attributes\n    Attr(#13) { // SourceFile\n      #14;\n    } // end SourceFile\n  } // Attributes\n} // end class BadMethodFlags\n");
        assemble("jcoder", "BadMethodFlags.jcod");
        checkCompile(true, "BadMethodFlagsTest.out", "-XDrawDiagnostics", "BadMethodFlagsTest.java");
    }
}
