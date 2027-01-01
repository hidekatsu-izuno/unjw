import java.lang.classfile.Attributes;
import java.lang.classfile.ClassFile;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.TreeSet;

/** Read only the supplied class files, including bridge methods and nested types. */
public class SwingDeclarations {
    private static final int ACCESS = Modifier.PUBLIC | Modifier.PROTECTED;
    private static void member(TreeSet<String> members, String name, String type, int flags) {
        if ((flags & ACCESS) != 0) {
            members.add(name + " " + type + " " + (flags & (ACCESS | Modifier.STATIC)));
        }
    }

    public static void main(String[] args) throws Exception {
        var parser = ClassFile.of();
        try (var files = Files.walk(Path.of(args[0], "javax", "swing"))) {
            for (var path : files.filter(p -> p.toString().endsWith(".class")).sorted().toList()) {
                var model = parser.parse(path);
                String name = model.thisClass().asInternalName();
                int flags = model.flags().flagsMask();
                var table = model.findAttribute(Attributes.innerClasses());
                if (table.isPresent()) {
                    for (var entry : table.get().classes()) {
                        if (entry.innerClass().asInternalName().equals(name)) {
                            flags = entry.flagsMask();
                            break;
                        }
                    }
                }
                if ((flags & ACCESS) == 0) continue;
                var members = new TreeSet<String>();
                for (var f : model.fields())
                    member(members, f.fieldName().stringValue(), f.fieldType().stringValue(), f.flags().flagsMask());
                for (var m : model.methods())
                    member(members, m.methodName().stringValue(), m.methodType().stringValue(), m.flags().flagsMask());
                var interfaces = new TreeSet<String>();
                for (var api : model.interfaces()) interfaces.add(api.asInternalName());
                var parent = model.superclass().map(c -> c.asInternalName()).orElse("");
                System.out.println(name + "\t" + parent + "\t" + String.join(",", interfaces)
                        + "\t" + model.flags().flagsMask() + "\t" + String.join("\t", members));
            }
        }
    }
}
