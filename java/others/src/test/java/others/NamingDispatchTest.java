// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.reflect.Proxy;
import java.util.Hashtable;
import javax.naming.*;
import javax.naming.directory.*;
import javax.naming.ldap.*;
import javax.naming.spi.InitialContextFactory;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class NamingDispatchTest {
    public static class Factory implements InitialContextFactory {
        public Context getInitialContext(Hashtable<?, ?> env) {
            Recorder recorder = (Recorder) env.get("test.recorder");
            return (Context) Proxy.newProxyInstance(getClass().getClassLoader(),
                    new Class<?>[]{LdapContext.class}, (proxy, method, args) -> {
                        recorder.operation = method.getName();
                        recorder.arguments = args;
                        throw recorder.failure;
                    });
        }
    }

    private static class Recorder {
        String operation;
        Object[] arguments;
        final NamingException failure = new ServiceUnavailableException("offline");
    }

    private static class Deferred extends InitialContext {
        Deferred() throws NamingException { super(true); }
        void connect(Hashtable<String, Object> env) throws NamingException {
            assertFalse(gotDefault);
            assertNull(defaultInitCtx);
            init(env);
            assertTrue(gotDefault);
            assertSame(env.get("test.recorder"), myProps.get("test.recorder"));
            assertSame(defaultInitCtx, getDefaultInitCtx());
            assertSame(defaultInitCtx, getURLOrDefaultInitCtx("a/b"));
            assertSame(defaultInitCtx, getURLOrDefaultInitCtx(new CompositeName("a/b")));
        }
    }

    @Test void explicitInitializationCachesTheProviderAcrossStringAndNameLookups() throws NamingException {
        var context = new Deferred();
        context.connect(environment());
        assertSame(provider.failure, assertThrows(NamingException.class, () -> context.lookup("a/b")));
        assertEquals("lookup", provider.operation);
        assertEquals("a/b", provider.arguments[0]);
        Name name = new CompositeName("a/b");
        assertSame(provider.failure, assertThrows(NamingException.class, () -> context.lookup(name)));
        assertSame(name, provider.arguments[0]);
    }

    @Test void clonedReferenceKeepsItsOriginalFactoryLocation() {
        class MutableReference extends Reference {
            MutableReference() { super("example.Item", "example.Factory", "file:/original/"); }
            void relocate() { classFactoryLocation = "file:/updated/"; }
        }
        var reference = new MutableReference();
        var copy = (Reference) reference.clone();
        reference.relocate();
        assertEquals("file:/original/", copy.getFactoryClassLocation());
        assertEquals("file:/updated/", reference.getFactoryClassLocation());
    }

    private final Recorder provider = new Recorder();

    private Hashtable<String, Object> environment() {
        Hashtable<String, Object> env = new Hashtable<>();
        env.put(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName());
        env.put("test.recorder", provider);
        return env;
    }

    @Test
    void defaultCompositionKeepsTheNameAndCopiesMutableInput() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name name = new CompositeName("a/b");
        Name copy = context.composeName(name, new CompositeName("prefix"));
        assertEquals(name, copy);
        assertNotSame(name, copy);
        assertEquals("a/b", context.composeName("a/b", "prefix"));
    }

    @Test
    void bindForwardsArgumentsAndPropagatesFailure46551() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        Object arg1 = new Object();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.bind(arg0, arg1)));
        assertEquals("bind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void bindForwardsArgumentsAndPropagatesFailure46552() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        Object arg1 = new Object();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.bind(arg0, arg1)));
        assertEquals("bind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void rebindForwardsArgumentsAndPropagatesFailure46553() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        Object arg1 = new Object();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rebind(arg0, arg1)));
        assertEquals("rebind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void rebindForwardsArgumentsAndPropagatesFailure46554() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        Object arg1 = new Object();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rebind(arg0, arg1)));
        assertEquals("rebind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void unbindForwardsArgumentsAndPropagatesFailure46555() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.unbind(arg0)));
        assertEquals("unbind", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void unbindForwardsArgumentsAndPropagatesFailure46556() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.unbind(arg0)));
        assertEquals("unbind", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void renameForwardsArgumentsAndPropagatesFailure46557() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        String arg1 = "other";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rename(arg0, arg1)));
        assertEquals("rename", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void renameForwardsArgumentsAndPropagatesFailure46558() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        Name arg1 = new CompositeName("other");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rename(arg0, arg1)));
        assertEquals("rename", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void listForwardsArgumentsAndPropagatesFailure46560() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.list(arg0)));
        assertEquals("list", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void listBindingsForwardsArgumentsAndPropagatesFailure46562() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.listBindings(arg0)));
        assertEquals("listBindings", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void destroySubcontextForwardsArgumentsAndPropagatesFailure46563() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.destroySubcontext(arg0)));
        assertEquals("destroySubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void destroySubcontextForwardsArgumentsAndPropagatesFailure46564() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.destroySubcontext(arg0)));
        assertEquals("destroySubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void createSubcontextForwardsArgumentsAndPropagatesFailure46565() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.createSubcontext(arg0)));
        assertEquals("createSubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void createSubcontextForwardsArgumentsAndPropagatesFailure46566() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.createSubcontext(arg0)));
        assertEquals("createSubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void lookupLinkForwardsArgumentsAndPropagatesFailure46567() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.lookupLink(arg0)));
        assertEquals("lookupLink", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void lookupLinkForwardsArgumentsAndPropagatesFailure46568() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.lookupLink(arg0)));
        assertEquals("lookupLink", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getNameParserForwardsArgumentsAndPropagatesFailure46569() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getNameParser(arg0)));
        assertEquals("getNameParser", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getNameParserForwardsArgumentsAndPropagatesFailure46570() throws NamingException {
        InitialContext context = new InitialContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getNameParser(arg0)));
        assertEquals("getNameParser", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void addToEnvironmentForwardsArgumentsAndPropagatesFailure46573() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        Object arg1 = new Object();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.addToEnvironment(arg0, arg1)));
        assertEquals("addToEnvironment", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void removeFromEnvironmentForwardsArgumentsAndPropagatesFailure46574() throws NamingException {
        InitialContext context = new InitialContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.removeFromEnvironment(arg0)));
        assertEquals("removeFromEnvironment", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getEnvironmentForwardsArgumentsAndPropagatesFailure46575() throws NamingException {
        InitialContext context = new InitialContext(environment());
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getEnvironment()));
        assertEquals("getEnvironment", provider.operation);
        assertNull(provider.arguments);
    }

    @Test
    void getNameInNamespaceForwardsArgumentsAndPropagatesFailure46577() throws NamingException {
        InitialContext context = new InitialContext(environment());
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getNameInNamespace()));
        assertEquals("getNameInNamespace", provider.operation);
        assertNull(provider.arguments);
    }

    @Test
    void getAttributesForwardsArgumentsAndPropagatesFailure46869() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getAttributes(arg0)));
        assertEquals("getAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, null}, provider.arguments);
    }

    @Test
    void getAttributesForwardsArgumentsAndPropagatesFailure46870() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        String[] arg1 = {"cn"};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getAttributes(arg0, arg1)));
        assertEquals("getAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void modifyAttributesForwardsArgumentsAndPropagatesFailure46871() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        int arg1 = DirContext.REPLACE_ATTRIBUTE;
        Attributes arg2 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.modifyAttributes(arg0, arg1, arg2)));
        assertEquals("modifyAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void modifyAttributesForwardsArgumentsAndPropagatesFailure46872() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        int arg1 = DirContext.REPLACE_ATTRIBUTE;
        Attributes arg2 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.modifyAttributes(arg0, arg1, arg2)));
        assertEquals("modifyAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void modifyAttributesForwardsArgumentsAndPropagatesFailure46873() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        ModificationItem[] arg1 = {new ModificationItem(DirContext.ADD_ATTRIBUTE, new BasicAttribute("cn", "a"))};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.modifyAttributes(arg0, arg1)));
        assertEquals("modifyAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void modifyAttributesForwardsArgumentsAndPropagatesFailure46874() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        ModificationItem[] arg1 = {new ModificationItem(DirContext.ADD_ATTRIBUTE, new BasicAttribute("cn", "a"))};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.modifyAttributes(arg0, arg1)));
        assertEquals("modifyAttributes", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void bindForwardsArgumentsAndPropagatesFailure46876() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        Object arg1 = new Object();
        Attributes arg2 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.bind(arg0, arg1, arg2)));
        assertEquals("bind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void rebindForwardsArgumentsAndPropagatesFailure46877() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        Object arg1 = new Object();
        Attributes arg2 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rebind(arg0, arg1, arg2)));
        assertEquals("rebind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void rebindForwardsArgumentsAndPropagatesFailure46878() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        Object arg1 = new Object();
        Attributes arg2 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.rebind(arg0, arg1, arg2)));
        assertEquals("rebind", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void createSubcontextForwardsArgumentsAndPropagatesFailure46879() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        Attributes arg1 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.createSubcontext(arg0, arg1)));
        assertEquals("createSubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void createSubcontextForwardsArgumentsAndPropagatesFailure46880() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        Attributes arg1 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.createSubcontext(arg0, arg1)));
        assertEquals("createSubcontext", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void getSchemaForwardsArgumentsAndPropagatesFailure46882() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getSchema(arg0)));
        assertEquals("getSchema", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getSchemaClassDefinitionForwardsArgumentsAndPropagatesFailure46883() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getSchemaClassDefinition(arg0)));
        assertEquals("getSchemaClassDefinition", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getSchemaClassDefinitionForwardsArgumentsAndPropagatesFailure46884() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getSchemaClassDefinition(arg0)));
        assertEquals("getSchemaClassDefinition", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46885() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        Attributes arg1 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46886() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        Attributes arg1 = new BasicAttributes("cn", "sample");
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46887() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        Attributes arg1 = new BasicAttributes("cn", "sample");
        String[] arg2 = {"cn"};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46888() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        Attributes arg1 = new BasicAttributes("cn", "sample");
        String[] arg2 = {"cn"};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46889() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        String arg1 = "(cn=example)";
        SearchControls arg2 = new SearchControls();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46890() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        String arg1 = "(cn=example)";
        SearchControls arg2 = new SearchControls();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46891() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        String arg0 = "record";
        String arg1 = "(cn={0})";
        Object[] arg2 = {"example"};
        SearchControls arg3 = new SearchControls();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2, arg3)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2, arg3}, provider.arguments);
    }

    @Test
    void searchForwardsArgumentsAndPropagatesFailure46892() throws NamingException {
        InitialDirContext context = new InitialDirContext(environment());
        Name arg0 = new CompositeName("record");
        String arg1 = "(cn={0})";
        Object[] arg2 = {"example"};
        SearchControls arg3 = new SearchControls();
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.search(arg0, arg1, arg2, arg3)));
        assertEquals("search", provider.operation);
        assertArrayEquals(new Object[]{arg0, arg1, arg2, arg3}, provider.arguments);
    }

    @Test
    void newInstanceForwardsArgumentsAndPropagatesFailure47019() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        Control[] arg0 = {new BasicControl("1.2.3")};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.newInstance(arg0)));
        assertEquals("newInstance", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void reconnectForwardsArgumentsAndPropagatesFailure47020() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        Control[] arg0 = {new BasicControl("1.2.3")};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.reconnect(arg0)));
        assertEquals("reconnect", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getConnectControlsForwardsArgumentsAndPropagatesFailure47021() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getConnectControls()));
        assertEquals("getConnectControls", provider.operation);
        assertNull(provider.arguments);
    }

    @Test
    void setRequestControlsForwardsArgumentsAndPropagatesFailure47022() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        Control[] arg0 = {new BasicControl("1.2.3")};
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.setRequestControls(arg0)));
        assertEquals("setRequestControls", provider.operation);
        assertArrayEquals(new Object[]{arg0}, provider.arguments);
    }

    @Test
    void getRequestControlsForwardsArgumentsAndPropagatesFailure47023() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getRequestControls()));
        assertEquals("getRequestControls", provider.operation);
        assertNull(provider.arguments);
    }

    @Test
    void getResponseControlsForwardsArgumentsAndPropagatesFailure47024() throws NamingException {
        InitialLdapContext context = new InitialLdapContext(environment(), null);
        assertSame(provider.failure, assertThrows(NamingException.class,
                () -> context.getResponseControls()));
        assertEquals("getResponseControls", provider.operation);
        assertNull(provider.arguments);
    }
}
