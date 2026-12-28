import java.security.Provider;

public class ProviderAliasProbe extends Provider {
    private ProviderAliasProbe() {
        super("Trial", 1.0, "trial");
    }

    public static void main(String[] args) {
        checkChain(false);
        checkChain(true);
        for (int i = 0; i < 3; i++) {
            Provider p = new ProviderAliasProbe();
            String alias = "Alg.Alias.MessageDigest.alias1";
            p.put(alias, "alg1");
            if (i == 1 && !p.getServices().isEmpty()) throw new AssertionError();
            if (i == 2 && p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
            p.put("MessageDigest.alg1", "class1");
            Service service = p.getService("MessageDigest", "alg1");
            if (service == null || p.getService("MessageDigest", "ALIAS1") != service
                    || p.getServices().size() != 1) throw new AssertionError(i);
            p.remove(alias);
            if (p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
            p.put(alias, "alg1");
            p.clear();
            p.put("MessageDigest.alg1", "class2");
            if (p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
        }
    }

    private static void checkChain(boolean reverse) {
        Provider p = new ProviderAliasProbe();
        String prefix = "Alg.Alias.MessageDigest.";
        if (reverse) p.put(prefix + "alias2", "alias1");
        if (!reverse) p.put("MessageDigest.alg", "class1");
        p.put(prefix + "alias1", "alg");
        if (reverse) p.put("MessageDigest.alg", "class1");
        if (!reverse) p.put(prefix + "alias2", "alias1");
        Service primary = p.getService("MessageDigest", "alg");
        if (primary == null || p.getService("MessageDigest", "ALIAS2") != primary
                || p.getServices().size() != 1) throw new AssertionError("chain");
        p.remove(prefix + "alias1");
        if (p.getService("MessageDigest", "alias2") != null) throw new AssertionError("removed");
        p.put(prefix + "alias1", "ALIAS2");
        if (p.getService("MessageDigest", "alias2") != null) throw new AssertionError("cycle");
        p.put(prefix + "alias1", "alg");
        if (p.getService("MessageDigest", "alias2") != primary) throw new AssertionError("restored");
    }
}
