import java.lang.module.ModuleDescriptor;
import java.lang.module.ModuleDescriptor.Version;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public class ModuleVersionHashProbe {
    static ModuleDescriptor.Requires requires(Version version) {
        for (ModuleDescriptor.Requires req : ModuleDescriptor.newModule("example")
                .requires(Set.of(), "dep", version).build().requires()) {
            if (req.name().equals("dep")) return req;
        }
        throw new AssertionError();
    }

    static void check(String a, String b) {
        Version first = Version.parse(a);
        Version second = Version.parse(b);
        Set<Version> versions = new HashSet<>();
        versions.add(first);
        if (!first.equals(second) || !versions.contains(second)
                || first.hashCode() != second.hashCode() || !first.toString().equals(a))
            throw new AssertionError(a + " vs " + b);
        ModuleDescriptor.Requires x = requires(first);
        ModuleDescriptor.Requires y = requires(second);
        if (!x.equals(y) || x.hashCode() != y.hashCode()) throw new AssertionError("requires");
    }

    static void restrictedType(String word, boolean restricted) {
        String type = "p." + word;
        ModuleDescriptor.newModule("m").uses(word + ".Service").mainClass(type + "Main");
        for (int op = 0; op < 4; ++op) {
            ModuleDescriptor.Builder builder = ModuleDescriptor.newModule("m");
            try {
                switch (op) {
                    case 0: builder.uses(type); break;
                    case 1: builder.mainClass(type); break;
                    case 2: builder.provides(type, List.of("p.Impl")); break;
                    case 3: builder.provides("p.Service", List.of("p.Impl", type)); break;
                }
                if (restricted) throw new AssertionError(type + " accepted by " + op);
            } catch (IllegalArgumentException e) {
                if (!restricted) throw e;
            }
        }
    }

    public static void main(String[] args) {
        check("1", "1.0.0");
        check("001.02", "1.2");
        check("1.0-beta", "1.0.0-beta.0");
        check("1-ea+2", "01-ea+02.0");
        System.out.println("JDK-8362427 PASS");
        check("1+02", "1.0+2.0");
        check("1+foo-bar", "1+foo+bar");
        for (String suffix : List.of("1", "foo", "foo+bar")) {
            Version build = Version.parse("1+" + suffix);
            Version pre = Version.parse("1-" + suffix);
            if (build.compareTo(pre) <= 0 || pre.compareTo(build) >= 0 || build.equals(pre))
                throw new AssertionError(suffix);
        }
        System.out.println("JDK-8250677 PASS");
        int release = Integer.parseInt(args[0]);
        restrictedType("var", release >= 10);
        restrictedType("yield", release >= 14);
        restrictedType("record", release >= 16);
        restrictedType("sealed", release >= 17);
        restrictedType("permits", release >= 17);
        System.out.println("JDK-8221374 PASS");
    }
}
