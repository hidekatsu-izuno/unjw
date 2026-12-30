import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.classfile.Attributes;
import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassModel;
import java.lang.module.ModuleFinder;
import java.lang.reflect.Modifier;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.jar.JarFile;

/** Check the library before patching java.desktop, so host classes cannot mask missing files. */
public class OptionalSwingDependencies {
    private static boolean visible(int flags) {
        return Modifier.isPublic(flags) || Modifier.isProtected(flags);
    }

    private static int visibility(int flags) {
        return Modifier.isPublic(flags) ? 2 : Modifier.isProtected(flags) ? 1 : 0;
    }

    private static int typeVisibility(ClassModel model) {
        // Nested types record protected access in InnerClasses.
        var attr = model.findAttribute(Attributes.innerClasses());
        if (attr.isPresent()) {
            for (var inner : attr.get().classes()) {
                if (inner.innerClass().asInternalName().equals(model.thisClass().asInternalName()))
                    return visibility(inner.flagsMask());
            }
        }
        return visibility(model.flags().flagsMask());
    }

    private static Map<String, Integer> members(ClassModel model) {
        Map<String, Integer> result = new HashMap<>();
        for (var field : model.fields()) {
            int flags = field.flags().flagsMask();
            if (visible(flags) && (flags & ClassFile.ACC_SYNTHETIC) == 0)
                result.put(field.fieldName().stringValue() + ":" + field.fieldType().stringValue(), visibility(flags));
        }
        for (var method : model.methods()) {
            int flags = method.flags().flagsMask();
            if (visible(flags) && (flags & ClassFile.ACC_SYNTHETIC) == 0)
                result.put(method.methodName().stringValue() + method.methodType().stringValue(), visibility(flags));
        }
        return result;
    }

    // Start from the reference module so even a whole missing package is detected.
    private static void checkStandardApi(JarFile jar) throws Exception {
        var parser = ClassFile.of();
        int types = 0, declarations = 0;
        Set<String> missing = new java.util.TreeSet<>();
        try (var desktop = ModuleFinder.ofSystem().find("java.desktop").orElseThrow().open()) {
            for (String path : desktop.list().filter(p -> p.startsWith("javax/swing/") &&
                    p.endsWith(".class") && !p.endsWith("/package-info.class")).toList()) {
                String name = path.substring(0, path.length() - 6).replace('/', '.');
                Class<?> type = Class.forName(name, false, ClassLoader.getPlatformClassLoader());
                if (!type.getModule().isExported(type.getPackageName())) continue;
                Class<?> enclosing = type;
                while (enclosing != null && visible(enclosing.getModifiers())) {
                    enclosing = enclosing.getDeclaringClass();
                }
                if (enclosing != null) continue;
                types++;
                var entry = jar.getJarEntry(path);
                if (entry == null) {
                    missing.add(name);
                    continue;
                }
                try (var reference = desktop.open(path).orElseThrow();
                     var actual = jar.getInputStream(entry)) {
                    var required = members(parser.parse(reference.readAllBytes()));
                    declarations += required.size();
                    var bundled = parser.parse(actual.readAllBytes());
                    if (typeVisibility(bundled) < visibility(type.getModifiers())) missing.add(name);
                    var present = members(bundled);
                    required.forEach((member, access) -> {
                        if (present.getOrDefault(member, 0) < access) missing.add(name + "." + member);
                    });
                }
            }
        }
        if (types == 0 || !missing.isEmpty()) throw new AssertionError("Missing Swing API " + missing);
        System.out.println("PASS Swing API (" + types + " types, " + declarations + " members)");
    }

    public static void main(String[] args) throws Exception {
        Set<String> bundled = new HashSet<>();
        try (JarFile jar = new JarFile(args[0])) {
            checkStandardApi(jar);
            jar.stream().map(entry -> entry.getName())
                    .filter(name -> name.endsWith(".class"))
                    .map(name -> name.substring(0, name.length() - 6).replace('/', '.'))
                    .forEach(bundled::add);
        }
        Set<String> external = new HashSet<>();
        var input = new BufferedReader(new InputStreamReader(System.in));
        for (String line; (line = input.readLine()) != null; ) {
            String[] parts = line.trim().split("\\s+");
            if (parts.length < 3 || !parts[1].equals("->") || !bundled.contains(parts[0])) continue;
            String name = parts[2];
            if (bundled.contains(name) || !external.add(name)) continue;
            Class<?> type = Class.forName(name, false, ClassLoader.getPlatformClassLoader());
            // Swing extends protected AWT member classes such as Container.AccessibleAWTContainer.
            int access = type.getModifiers();
            if (name.startsWith("javax.swing.") || name.startsWith("sun.") || name.startsWith("com.sun.")
                    || !type.getModule().isExported(type.getPackageName())
                    || !(Modifier.isPublic(access) || Modifier.isProtected(access))) {
                throw new AssertionError(line);
            }
        }
        if (!external.contains("java.awt.Component")) throw new AssertionError("No AWT dependencies found");
        System.out.println("PASS Swing public API dependencies (" + external.size() + " external classes)");
    }
}
