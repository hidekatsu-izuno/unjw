import java.rmi.server.LogStream;
import java.util.Locale;
import javax.naming.InvalidNameException;
import javax.naming.ldap.LdapName;
import javax.naming.ldap.Rdn;

@SuppressWarnings("deprecation")
public class CoreLibraryNamesProbe {
    static void ldap() throws Exception {
        LdapName name = new LdapName("");
        if (!name.isEmpty()) throw new AssertionError("empty DN");
        name.add("cn=b");
        for (int op = 0; op < 5; ++op) {
            try {
                switch (op) {
                    case 0: new Rdn(""); break;
                    case 1: new LdapName("cn=b,"); break;
                    case 2: new LdapName("cn=b;"); break;
                    case 3: name.add(""); break;
                    case 4: name.add(0, ""); break;
                }
                throw new AssertionError("empty RDN " + op);
            } catch (InvalidNameException expected) {
                if (name.size() != 1 || !"cn=b".equals(name.toString()))
                    throw new AssertionError("failed add changed name");
            }
        }
        if (new LdapName("cn=b\\,").size() != 1 || !"".equals(new Rdn("cn=").getValue()))
            throw new AssertionError("valid RDN");
        System.out.println("JDK-8391649 PASS");
    }

    public static void main(String[] args) throws Exception {
        ldap();
        Locale saved = Locale.getDefault();
        try {
            Locale.setDefault(Locale.forLanguageTag("tr"));
            if (LogStream.parseLevel("silent") != 0 || LogStream.parseLevel("brief") != 10
                    || LogStream.parseLevel("bri") != 10 || LogStream.parseLevel("17") != 17
                    || LogStream.parseLevel("unknown") != -1) throw new AssertionError("log level");
        } finally {
            Locale.setDefault(saved);
        }
        System.out.println("JDK-7065230 PASS");
    }
}
