// SPDX-License-Identifier: Apache-2.0
package others;

import java.security.*;
import java.util.*;
import javax.security.auth.Subject;
import javax.security.auth.SubjectDomainCombiner;
import javax.security.auth.x500.X500Principal;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation"})
public class ScopedIdentityTest {
    static class Directory extends IdentityScope {
        final Map<String, Identity> entries = new LinkedHashMap<>();
        Directory() { super(); }
        Directory(String name, IdentityScope parent) throws KeyManagementException { super(name, parent); }
        public int size() { return entries.size(); }
        public Identity getIdentity(String name) { return entries.get(name); }
        public Identity getIdentity(PublicKey key) {
            return entries.values().stream().filter(i -> key.equals(i.getPublicKey())).findFirst().orElse(null);
        }
        public void addIdentity(Identity entry) throws KeyManagementException {
            if (entries.putIfAbsent(entry.getName(), entry) != null)
                throw new KeyManagementException("duplicate name");
        }
        public void removeIdentity(Identity entry) throws KeyManagementException {
            if (!entries.remove(entry.getName(), entry)) throw new KeyManagementException("absent");
        }
        public Enumeration<Identity> identities() { return Collections.enumeration(entries.values()); }
    }

    static class Member extends Identity {
        Member() { super(); }
        Member(String name) { super(name); }
        boolean sameKeyAndName(Identity other) { return super.identityEquals(other); }
    }

    static class Author extends Signer {
        Author() { super(); }
        Author(String name, IdentityScope scope) throws KeyManagementException { super(name, scope); }
    }

    @Test void scopeRegistrationAndRemovalAffectBothLookupPaths() throws Exception {
        IdentityScope root = new Directory();
        IdentityScope team = new Directory("team", root);
        assertSame(team, root.getIdentity("team"));
        assertEquals(1, root.size());
        Signer author = new Author("writer", team);
        var key = KeyPairGenerator.getInstance("Ed25519").generateKeyPair().getPublic();
        author.setPublicKey(key);
        assertEquals("[Signer]writer[team]", author.toString());
        assertSame(author, team.getIdentity(key));
        assertEquals(List.of(author), Collections.list(team.identities()));
        assertThrows(KeyManagementException.class, () -> new Author("writer", team));
        assertTrue(team.toString().endsWith("[1]"));
        team.removeIdentity(author);
        assertNull(team.getIdentity(key));
        assertNull(team.getIdentity("writer"));
        assertThrows(KeyManagementException.class, () -> team.removeIdentity(author));
        team.addIdentity(author);
        assertEquals(1, team.size());
    }

    @Test void identityComparisonDistinguishesAnAbsentPublicKeyFromAMatchingOne() throws Exception {
        var member = new Member();
        Identity identity = member;
        var signer = new Author();
        assertTrue(member.sameKeyAndName(signer));
        assertEquals(identity.getName(), identity.toString());
        identity.setInfo("reviewer");
        assertEquals("reviewer", identity.getInfo());
        assertEquals(identity.hashCode(), new Member(identity.getName()).hashCode());
        var key = KeyPairGenerator.getInstance("Ed25519").generateKeyPair().getPublic();
        identity.setPublicKey(key);
        assertFalse(member.sameKeyAndName(signer));
        signer.setPublicKey(key);
        assertTrue(member.sameKeyAndName(signer));
    }

    public record Reports(Principal owner) implements Policy.Parameters {}

    public static class OwnerPolicy extends PolicySpi {
        final Reports config;
        public OwnerPolicy(Policy.Parameters params) {
            config = (Reports) InvocationEvidence.observed(Policy.Parameters.class, params);
        }
        protected boolean engineImplies(ProtectionDomain domain, Permission permission) {
            InvocationEvidence.callback();
            return Arrays.asList(domain.getPrincipals()).contains(config.owner()) && domain.implies(permission);
        }
    }

    @Test void subjectPrincipalsApplyToTheCombinedDomainOnly() throws Exception {
        var user = new X500Principal("CN=reporter");
        var subject = new Subject(false, Set.of(user), Set.of(), Set.of());
        var permissions = new Permissions();
        var read = new PropertyPermission("report.name", "read");
        permissions.add(read);
        var domain = new ProtectionDomain(null, permissions, getClass().getClassLoader(), new Principal[0]);
        DomainCombiner combiner = new SubjectDomainCombiner(subject);
        var result = combiner.combine(new ProtectionDomain[]{domain}, null);
        assertArrayEquals(new Principal[]{user}, result[0].getPrincipals());
        assertEquals(0, domain.getPrincipals().length);
        var provider = new Provider("ReportPolicy", "1", "fixture") {};
        provider.put("Policy.Local", OwnerPolicy.class.getName());
        var policy = Policy.getInstance("Local", new Reports(user), provider);
        assertFalse(policy.implies(domain, read));
        assertTrue(policy.implies(result[0], read));
        assertFalse(policy.implies(result[0], new PropertyPermission("report.name", "write")));
    }
}
