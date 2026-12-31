// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.security.*;
import java.util.*;
import javax.security.auth.AuthPermission;
import javax.security.auth.Subject;
import javax.security.auth.kerberos.*;
import javax.security.auth.x500.X500Principal;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"removal", "deprecation"})
class PermissionBehaviorTest {
    private static final class ReportPermission extends BasicPermission {
        ReportPermission(String name) { super(name); }
    }

    @Test void wildcardMatchesOnlyDescendantsOfTheSamePermissionClass() {
        Permission group = new ReportPermission("report.*");
        Permission item = new ReportPermission("report.print");
        Permission copy = new ReportPermission("report.print");
        assertTrue(group.implies(item));
        assertFalse(item.implies(group));
        assertFalse(group.implies(new ReportPermission("report")));
        assertFalse(group.implies(new AuthPermission("report.print", null)));
        assertTrue(item.equals(copy));
        assertEquals(item.hashCode(), copy.hashCode());
        assertThrows(SecurityException.class, () -> item.checkGuard(new Object()));
        var denied = new AccessControlException("denied", item);
        assertSame(item, denied.getPermission());
        var unresolved = new UnresolvedPermission("unknown.Reports", "report.print", null, null);
        assertTrue(unresolved.toString().contains("report.print"));
        assertFalse(unresolved.implies(item));
    }

    @Test void universalPermissionCollectionRejectsOtherTypesAndFreezesWithTheDomain() {
        var all = new AllPermission();
        var item = new ReportPermission("report.preview");
        PermissionCollection collection = all.newPermissionCollection();
        assertFalse(collection.implies(item));
        assertThrows(IllegalArgumentException.class, () -> collection.add(item));
        collection.add(all);
        assertTrue(collection.implies(item));
        assertTrue(all.implies(item));
        assertEquals(new AllPermission("ignored", "ignored").hashCode(), all.hashCode());
        assertTrue(collection.toString().contains("AllPermission"));
        var fixed = new ProtectionDomain(null, collection);
        assertTrue(fixed.staticPermissionsOnly());
        assertTrue(fixed.implies(item));
        assertThrows(SecurityException.class, () -> collection.add(all));
        var principal = new X500Principal("CN=reporter");
        var scoped = new ProtectionDomain(null, null, getClass().getClassLoader(), new Principal[]{principal});
        assertFalse(scoped.staticPermissionsOnly());
        assertFalse(scoped.implies(item));
        assertTrue(scoped.toString().contains("reporter"));
    }

    private static class Reports extends PermissionCollection {
        private final Set<Permission> entries = new LinkedHashSet<>();
        Reports() { super(); }
        public void add(Permission value) {
            if (isReadOnly()) throw new SecurityException();
            entries.add(value);
        }
        public boolean implies(Permission target) { return entries.stream().anyMatch(p -> p.implies(target)); }
        public Enumeration<Permission> elements() { return Collections.enumeration(entries); }
    }

    @Test void policyDefaultsExposeNoPermissionsForAnEmptyDomain() {
        class Empty extends Policy { Empty() { super(); } }
        class Defaults extends PolicySpi {
            Defaults() { super(); }
            protected boolean engineImplies(ProtectionDomain context, Permission value) { return context.implies(value); }
            void check(ProtectionDomain domain, Permission granted) {
                assertSame(Policy.UNSUPPORTED_EMPTY_COLLECTION, super.engineGetPermissions(domain));
                assertSame(Policy.UNSUPPORTED_EMPTY_COLLECTION, super.engineGetPermissions(domain.getCodeSource()));
                super.engineRefresh();
                assertTrue(engineImplies(domain, granted));
            }
        }
        var rules = new Reports();
        var read = new ReportPermission("report.read");
        rules.add(read);
        var domain = new ProtectionDomain(null, rules);
        assertFalse(new Empty().implies(domain, read));
        new Defaults().check(domain, read);
        assertTrue(rules.toString().contains("report.read"));
        assertFalse(domain.implies(new ReportPermission("report.edit")));
    }

    @Test void privilegedCallbacksRestoreTheOriginalSubjectOnSuccessAndFailure() throws Exception {
        var before = Subject.current();
        var owner = new Subject();
        Principal principal = new KerberosPrincipal("analyst@EXAMPLE.TEST");
        owner.getPrincipals().add(principal);
        assertEquals("analyst@EXAMPLE.TEST", principal.toString());
        assertTrue(owner.toString().contains("analyst@EXAMPLE.TEST"));
        assertTrue(owner.getPrivateCredentials(String.class).isEmpty());
        PrivilegedAction<Subject> read = Subject::current;
        assertSame(before, read.run());
        assertSame(owner, Subject.doAsPrivileged(owner, read, null));
        assertSame(before, Subject.current());
        var failure = new IOException("local");
        PrivilegedExceptionAction<Void> checked = () -> { throw failure; };
        assertSame(failure, assertThrows(IOException.class, checked::run));
        var wrapped = assertThrows(PrivilegedActionException.class,
                () -> Subject.doAsPrivileged(owner, checked, null));
        assertSame(failure, wrapped.getException());
        assertSame(before, Subject.current());
    }

    @Test void serviceActionsNormalizeCaseAndDelegationKeepsTheExactPair() {
        var principal = new KerberosPrincipal("print/host@EXAMPLE.TEST");
        var service = new ServicePermission(principal.toString(), "accept,initiate");
        var other = new ServicePermission(principal.toString(), "INITIATE,ACCEPT");
        assertTrue(service.equals(other));
        assertEquals(service.hashCode(), other.hashCode());
        assertFalse(service.equals(new ServicePermission(principal.toString(), "accept")));
        var pair = "\"user@EXAMPLE.TEST\" \"print/host@EXAMPLE.TEST\"";
        var grant = new DelegationPermission(pair, null);
        var collection = grant.newPermissionCollection();
        collection.add(grant);
        var copy = new DelegationPermission(pair);
        assertTrue(grant.equals(copy));
        assertEquals(grant.hashCode(), copy.hashCode());
        assertTrue(collection.implies(copy));
        assertFalse(collection.implies(new DelegationPermission(pair.replace("print", "other"))));
    }
}
