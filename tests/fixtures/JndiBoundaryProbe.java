import java.util.Properties;
import javax.naming.*;
import javax.naming.directory.BasicAttributes;
import javax.naming.ldap.*;

public class JndiBoundaryProbe {
    static void check(Name name, Name extra, String item) throws Exception {
        for (int i : new int[]{Integer.MIN_VALUE, -1, 2}) {
            for (int op = 0; op < 6; op++) {
                Name n = (Name) name.clone();
                try {
                    switch (op) {
                        case 0: n.get(i); break;
                        case 1: n.getPrefix(i); break;
                        case 2: n.getSuffix(i); break;
                        case 3: n.add(i, item); break;
                        case 4: n.addAll(i, extra); break;
                        case 5: n.remove(i); break;
                    }
                    System.out.println("success " + n);
                } catch (Exception ex) {
                    System.out.println(i + "/" + op + " " + ex.getClass().getSimpleName() + " " + n);
                }
            }
        }
        name.add(item);
        name.addAll(extra);
        System.out.println(name);
    }
    public static void main(String[] args) throws Exception {
        check(new CompositeName("a"), new CompositeName("b"), "c");
        Properties p = new Properties();
        p.setProperty("jndi.syntax.direction","left_to_right");
        p.setProperty("jndi.syntax.separator","/");
        check(new CompoundName("a",p), new CompoundName("b",p), "c");
        check(new LdapName("cn=a"), new LdapName("cn=b"), "cn=c");
        for (int i : new int[]{Integer.MIN_VALUE, -1, 2}) {
            LdapName dn = new LdapName("cn=a");
            for (int action = 0; action < 3; action++) {
                try {
                    if (action == 0) dn.getRdn(i);
                    if (action == 1) dn.add(i, new Rdn("cn=y"));
                    if (action == 2) dn.addAll(i, new LdapName("cn=z").getRdns());
                    System.out.println("success " + dn);
                } catch (Exception ex) {
                    System.out.println(i + "/" + action + " " + ex.getClass().getSimpleName() + " " + dn);
                }
            }
        }
        for (String s : new String[]{"cn=x,", ",cn=x", "cn=x,,dc=y", "", " "}) {
            try {
                LdapName dn = new LdapName(s);
                System.out.println(s + ":" + dn.size() + " " + dn.getRdns());
            } catch (Exception ex) {
                System.out.println("empty " + ex.getClass().getSimpleName());
            }
        }
        for (int op = 0; op < 5; op++) {
            try {
                Rdn r = op == 0 ? new Rdn(new BasicAttributes())
                    : op == 1 ? new Rdn(new BasicAttributes("cn", "x")) : new Rdn("");
                if (op == 3) System.out.println(r.getType());
                if (op == 4) System.out.println(r.getValue());
                System.out.println("size " + r.size() + " " + r);
            } catch (Exception ex) {
                System.out.println("rdn " + op + " " + ex.getClass().getSimpleName());
            }
        }
    }
}

