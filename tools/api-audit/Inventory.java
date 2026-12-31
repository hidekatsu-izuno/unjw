import java.io.*;
import java.lang.classfile.*;
import java.lang.module.*;
import java.nio.file.*;
import java.util.*;
import static java.lang.reflect.Modifier.*;

// Reuse the scope and visibility rules from the declaration compatibility check.
class Inventory extends JavaSeDeclarations {
    static PrintWriter out;
    static Path runtime;
    static final Map<String,Type> standard = new HashMap<>();
    static final Map<String,ClassModel> models = new TreeMap<>();
    static final Map<String,Type> types = new TreeMap<>();
    static final Set<String> unstable = new HashSet<>();

    public static void main(String[] args) throws IOException {
        if (Runtime.version().feature() != 25) throw new IOException("Use JDK 25");
        runtime = Path.of(args[0]);
        if (!Files.isDirectory(runtime.resolve("java.base")) ||
            !Files.isDirectory(runtime.resolve("jakarta"))) throw new IOException("Export platform declarations first");
        for (String jar : Files.readAllLines(Path.of(args[2]))) {
            try (var fs = FileSystems.newFileSystem(Path.of(jar));
                 var paths = Files.walk(fs.getPath("/jakarta"))) {
                for (var file : paths.filter(p -> p.toString().endsWith(".class")).toList()) {
                    String path = file.toString();
                    standard.put(path.substring(1, path.length()-6), read(file, false));
                }
            }
        }
        var finder = ModuleFinder.ofSystem();
        Set<String> se = new HashSet<>();
        for (var r : finder.find("java.se").orElseThrow().descriptor().requires()) se.add(r.name());
        try (var writer = new PrintWriter(Files.newBufferedWriter(Path.of(args[1])))) {
            out = writer;
            out.println("platform\tmodule\tpackage\tclass\tkind\tname\tdescriptor\taccess\tscope\tdeclaration");
            for (var mod : finder.findAll().stream().map(ModuleReference::descriptor).sorted().toList()) {
                for (var e : mod.exports().stream().sorted().toList()) {
                    if (!e.isQualified()) inventory(mod.name(), e.source(), se.contains(mod.name()), false);
                }
            }
            try (var paths = Files.walk(runtime.resolve("jakarta"))) {
                for (var dir : paths.filter(Files::isDirectory).sorted().toList()) {
                    inventory("jakarta", runtime.relativize(dir).toString().replace('/', '.'), false, true);
                }
            }
            if (out.checkError()) throw new IOException("Cannot write inventory");
        }
    }

    static void inventory(String module, String pkg, boolean se, boolean jakarta) throws IOException {
        models.clear(); types.clear(); unstable.clear();
        String prefix = pkg.replace('.', '/') + "/";
        Path ref = jakarta ? runtime : modules.resolve(module);
        Path actual = jakarta ? runtime : runtime.resolve(module);
        Map<String,Type> found = new HashMap<>();
        try (var files = Files.newDirectoryStream(ref.resolve(prefix), "*.class")) {
            for (Path file : files) {
                var model = parser.parse(file);
                String id = model.thisClass().asInternalName();
                models.put(id, model);
                types.put(id, read(file, false));
                if (!jakarta && preview(model)) unstable.add(id);
                Path candidate = actual.resolve(id + ".class");
                if (Files.isRegularFile(candidate)) found.put(id, read(candidate, false));
            }
        }
        for (var entry : models.entrySet()) {
            String id = entry.getKey();
            if (!exposed(types, id) || id.endsWith("/package-info")) continue;
            var model = entry.getValue();
            Type type = types.get(id);
            boolean isPreview = unstable.contains(prefix + "package-info");
            for (String c = id; c != null; c = types.get(c).owner()) isPreview |= unstable.contains(c);
            String scope = jakarta ? (exposed(standard, id) ? "jakarta" : "jakarta-extra") : isPreview ? "preview" :
                se && inScope(pkg) && inScope(pkg, id.substring(prefix.length())) ? "java-se" : "other-jdk";
            Type impl = found.get(id);
            boolean present = exposed(found, id) && matches(type.flags(), impl.flags(), KIND);
            String base = (jakarta ? "Jakarta" : "JDK") + "\t" + module + "\t" + pkg + "\t" + id.replace('/', '.') + "\t";
            emit(base, "class", "", "", type.flags(), scope, present);
            for (var f : model.fields()) {
                if (visible(f.flags().flagsMask()))
                    member(base, id, scope, present ? impl : null, "field", f.fieldName().stringValue(),
                           f.fieldType().stringValue(), f.flags().flagsMask(), preview(f));
            }
            for (var m : model.methods()) {
                int flags = m.flags().flagsMask();
                if (visible(flags) && (flags & ClassFile.ACC_BRIDGE) == 0)
                    member(base, id, scope, present ? impl : null, "method", m.methodName().stringValue(),
                           m.methodType().stringValue(), flags, preview(m));
            }
        }
    }

    static void member(String base, String id, String scope, Type impl, String kind, String name,
                       String desc, int flags, boolean preview) {
        String key = kind.equals("method") ? "M " + name + desc : "F " + name + " " + desc;
        Integer actual = impl == null ? null : impl.members().get(key);
        if (scope.equals("jakarta") && !standard.get(id).members().containsKey(key)) scope = "jakarta-extra";
        if (preview && !scope.startsWith("jakarta")) scope = "preview";
        if (scope.equals("java-se") && !memberInScope(id, name)) scope = "other-jdk";
        emit(base, kind, name, desc, flags, scope, actual != null && matches(flags, actual, STATIC));
    }

    static void emit(String base, String kind, String name, String desc, int flags, String scope, boolean match) {
        String access = (isPublic(flags) ? "public" : "protected") + (isStatic(flags) ? " static" : "");
        out.println(base + String.join("\t", kind, name, desc, access, scope, match ? "yes" : "no"));
    }
}
