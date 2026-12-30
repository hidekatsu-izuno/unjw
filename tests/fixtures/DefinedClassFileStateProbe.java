import java.lang.classfile.Attributes;
import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassHierarchyResolver;
import java.lang.classfile.ClassHierarchyResolver.ClassHierarchyInfo;

public class DefinedClassFileStateProbe extends ClassLoader {
    public static class Reader {
        public static Object[] values() {
            return new Object[] {
                ClassFile.of(), ClassHierarchyResolver.defaultResolver(),
                Attributes.deprecated(), Attributes.synthetic(), Attributes.lineNumberTable(),
                ClassHierarchyInfo.ofInterface(), ClassHierarchyInfo.ofClass(null)
            };
        }
    }

    private Object[] read() throws Exception {
        try (var input = getResourceAsStream("Reader.bin")) {
            var bytes = input.readAllBytes();
            var reader = defineClass("DefinedClassFileStateProbe$Reader", bytes, 0, bytes.length);
            return (Object[]) reader.getMethod("values").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        var first = new DefinedClassFileStateProbe().read();
        Object[] main = {
            ClassFile.of(), ClassHierarchyResolver.defaultResolver(),
            Attributes.deprecated(), Attributes.synthetic(), Attributes.lineNumberTable(),
            ClassHierarchyInfo.ofInterface(), ClassHierarchyInfo.ofClass(null)
        };
        var second = new DefinedClassFileStateProbe().read();
        for (int i = 0; i < main.length; i++) {
            if (main[i] == null || first[i] == null || second[i] == null) throw new AssertionError(i);
            System.out.println(i + " " + (first[i] == main[i]) + " " + (first[i] == second[i]));
        }
        System.out.println("local " + (ClassHierarchyResolver.defaultResolver() == main[1])
                + " " + (ClassHierarchyInfo.ofInterface() == main[5]));
        System.out.println("mappers " + (first[2] != second[3])
                + " " + ((java.lang.classfile.AttributeMapper<?>) first[4]).name());
    }
}
