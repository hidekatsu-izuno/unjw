// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.naming.*;
import javax.naming.directory.*;
import javax.naming.ldap.*;
import javax.naming.spi.*;
import org.apache.naming.NamingContext;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class DirectoryResolutionTest {
    static class Partial extends ResolveResult {
        Partial(Object value, Name rest) {
            super();
            setResolvedObj(value);
            setRemainingName(rest);
        }
    }

    @Test void resolverStopsAtTheFirstAssignablePrefixAndCopiesTheRemainingName() throws Exception {
        Context root = new NamingContext(new Hashtable<>(), "sample");
        try {
            Context group = root.createSubcontext("people");
            group.bind("item", "rose");
            Resolver resolver = new Resolver() {
                public ResolveResult resolveToClass(String name, Class<? extends Context> type) throws NamingException {
                    return resolveToClass(new CompositeName(name), type);
                }
                public ResolveResult resolveToClass(Name name, Class<? extends Context> type) throws NamingException {
                    Object prefix = root.lookup(name.getPrefix(1));
                    if (!type.isInstance(prefix)) throw new NotContextException(name.toString());
                    return new Partial(prefix, name.getSuffix(1));
                }
            };
            var path = new CompositeName("people/item");
            var result = resolver.resolveToClass(path, Context.class);
            path.remove(1);
            assertEquals("item", result.getRemainingName().toString());
            var partial = resolver.resolveToClass("people/item", Context.class);
            var found = assertInstanceOf(Context.class, partial.getResolvedObj());
            assertEquals("rose", found.lookup(partial.getRemainingName()));
            assertThrows(NotContextException.class, () -> resolver.resolveToClass("people/item", DirContext.class));
        } finally {
            root.close();
        }
    }

    record Person(String id, String label) {}
    static class Encode implements DirStateFactory {
        public Object getStateToBind(Object obj, Name name, Context ctx, Hashtable<?, ?> env) {
            return obj instanceof Person p ? p.id : null;
        }
        public Result getStateToBind(Object obj, Name name, Context ctx, Hashtable<?, ?> env, Attributes attrs) {
            if (!(obj instanceof Person p)) return null;
            Attributes copy = (Attributes) attrs.clone();
            copy.put("label", p.label);
            return new Result(p.id, copy);
        }
    }
    static class Decode implements DirObjectFactory {
        public Object getObjectInstance(Object obj, Name name, Context ctx, Hashtable<?, ?> env) { return null; }
        public Object getObjectInstance(Object obj, Name name, Context ctx, Hashtable<?, ?> env, Attributes attrs)
                throws NamingException {
            return new Person((String) obj, (String) attrs.get("label").get());
        }
    }

    @Test void directoryStatePreservesExtraAttributesAndReconstructsTheObject() throws Exception {
        DirStateFactory encoder = new Encode();
        StateFactory plain = encoder;
        ObjectFactoryBuilder builder = (value, env) -> new Decode();
        var user = new Person("42", "Rose");
        var entry = new CompositeName("users/42");
        var tags = new BasicAttributes("team", "red");
        var env = new Hashtable<>();
        assertEquals("42", plain.getStateToBind(user, entry, null, env));
        var state = encoder.getStateToBind(user, entry, null, env, tags);
        assertNull(tags.get("label"));
        assertEquals("red", state.getAttributes().get("team").get());
        DirObjectFactory decoder = assertInstanceOf(DirObjectFactory.class,
                builder.createObjectFactory(state.getObject(), env));
        assertEquals(user, decoder.getObjectInstance(state.getObject(), entry, null, env, state.getAttributes()));
        assertNull(encoder.getStateToBind(123, entry, null, env, tags));
    }

    static class Referrals extends ReferralException {
        int position;
        final List<String> targets = List.of("north", "south");
        Referrals() { super(); }
        Referrals(String message) { super(message); }
        public Object getReferralInfo() { return position < targets.size() ? targets.get(position) : null; }
        public boolean skipReferral() { return ++position < targets.size(); }
        public void retryReferral() { if (position > 0) position--; }
        public Context getReferralContext() throws NamingException { return getReferralContext(new Hashtable<>()); }
        public Context getReferralContext(Hashtable<?, ?> env) throws NamingException {
            if (getReferralInfo() == null) throw new NoInitialContextException();
            var result = new NamingContext(new Hashtable<>(), "local");
            result.bind("target", getReferralInfo());
            if (env.containsKey("label")) result.bind("label", env.get("label"));
            position++;
            return result;
        }
    }

    static class LdapReferrals extends LdapReferralException {
        final Referrals route = new Referrals();
        LdapReferrals() { super(); }
        LdapReferrals(String message) { super(message); }
        public Object getReferralInfo() { return route.getReferralInfo(); }
        public boolean skipReferral() { return route.skipReferral(); }
        public void retryReferral() { route.retryReferral(); }
        public Context getReferralContext() throws NamingException { return route.getReferralContext(); }
        public Context getReferralContext(Hashtable<?, ?> env) throws NamingException {
            return route.getReferralContext(env);
        }
        public Context getReferralContext(Hashtable<?, ?> env, Control[] controls) throws NamingException {
            Context result = route.getReferralContext(env);
            result.bind("controls", controls.clone());
            return result;
        }
    }

    @Test void retryRepeatsTheLastTargetAndSkipAdvancesToTheNext() throws Exception {
        ReferralException referral = new Referrals("moved");
        assertEquals("moved", referral.getMessage());
        assertEquals("north", referral.getReferralInfo());
        assertEquals("north", referral.getReferralContext().lookup("target"));
        referral.retryReferral();
        assertTrue(referral.skipReferral());
        var env = new Hashtable<String, String>();
        env.put("label", "alternate");
        var result = referral.getReferralContext(env);
        assertEquals("south", result.lookup("target"));
        assertEquals("alternate", result.lookup("label"));
        assertNull(referral.getReferralInfo());
        assertThrows(NoInitialContextException.class, referral::getReferralContext);
    }

    @Test void ldapReferralCopiesControlsOnlyForTheRequestedTarget() throws Exception {
        LdapReferralException referral = new LdapReferrals();
        assertEquals("north", referral.getReferralContext().lookup("target"));
        var env = new Hashtable<String, String>();
        env.put("label", "second");
        assertEquals("second", referral.getReferralContext(env).lookup("label"));
        LdapReferralException controlled = new LdapReferrals("follow");
        assertEquals("follow", controlled.getMessage());
        Control[] controls = {new BasicControl("1.2.3")};
        var result = controlled.getReferralContext(env, controls);
        controls[0] = null;
        assertEquals("1.2.3", ((Control[]) result.lookup("controls"))[0].getID());
        assertEquals("north", result.lookup("target"));
    }
}
