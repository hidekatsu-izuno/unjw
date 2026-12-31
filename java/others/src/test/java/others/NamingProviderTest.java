// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.ByteArrayInputStream;
import java.nio.file.*;
import java.util.*;
import javax.naming.*;
import javax.naming.directory.*;
import org.apache.naming.NamingContext;
import org.apache.naming.resources.FileDirContext;
import org.apache.naming.resources.ResourceAttributes;
import org.junit.jupiter.api.*;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class NamingProviderTest {
    @TempDir Path root;
    private final Context context = new NamingContext(new Hashtable<>(), "test");
    private final FileDirContext files = new FileDirContext();
    NamingProviderTest() throws NamingException {}

    @BeforeEach void configure() { files.setDocBase(root.toString()); }
    @AfterEach void close() throws NamingException {
        files.close();
        context.close();
    }

    @Test void nestedBindingsCanBeReplacedRenamedAndRemoved() throws Exception {
        Name group = new CompositeName("group");
        Context child = context.createSubcontext(group);
        Name key = new CompositeName("item");
        child.bind(key, "one");
        assertEquals("one", context.lookup("group/item"));
        assertThrowsExactly(NamingException.class, () -> child.bind(key, "duplicate"));
        assertEquals("one", child.lookup(key));
        child.rebind(key, "two");
        assertEquals("two", child.lookupLink(key));
        child.rename(key, new CompositeName("moved"));
        assertThrows(NameNotFoundException.class, () -> child.lookup(key));
        child.rebind("moved", "three");
        child.rename("moved", "renamed");
        assertEquals("three", context.lookup("group/renamed"));
        child.unbind(new CompositeName("renamed"));
        assertThrows(NameNotFoundException.class, () -> context.lookup("group/renamed"));
        context.destroySubcontext(group);
        assertThrows(NameNotFoundException.class, () -> context.lookup(group));
        context.createSubcontext("next");
        context.bind("next/key", "last");
        context.unbind("next/key");
        context.destroySubcontext("next");
        assertFalse(context.list("").hasMore());
    }

    @Test void nameCompositionDoesNotAlterInputAndEnvironmentTracksReplacement() throws Exception {
        Name prefix = context.getNameParser("").parse("root");
        Name item = context.getNameParser(new CompositeName()).parse("sub/key");
        assertEquals("root/sub/key", context.composeName(item, prefix).toString());
        assertEquals("root/sub/key", context.composeName("sub/key", "root"));
        assertEquals("root", prefix.toString());
        assertEquals("sub/key", item.toString());
        assertNull(context.addToEnvironment("mode", "one"));
        assertEquals("one", context.addToEnvironment("mode", "two"));
        assertEquals("two", context.getEnvironment().get("mode"));
        assertEquals("two", context.removeFromEnvironment("mode"));
        assertFalse(context.getEnvironment().containsKey("mode"));
        assertThrows(OperationNotSupportedException.class, context::getNameInNamespace);
    }

    @Test void fileAttributesFollowBindAndReplacementThroughBothNameForms() throws Exception {
        DirContext directory = files;
        var attributes = new BasicAttributes();
        Name folder = new CompositeName("folder");
        directory.createSubcontext(folder, attributes);
        directory.createSubcontext("other", attributes);
        Name file = new CompositeName("folder/a");
        directory.bind(file, new ByteArrayInputStream(new byte[]{1, 2}), attributes);
        directory.bind("other/b", new ByteArrayInputStream(new byte[]{4}), attributes);
        assertArrayEquals(new byte[]{1, 2}, Files.readAllBytes(root.resolve("folder/a")));
        assertEquals(2, ((ResourceAttributes) directory.getAttributes(file)).getContentLength());
        assertEquals(1, ((ResourceAttributes) directory.getAttributes("other/b")).getContentLength());
        directory.rebind(file, new ByteArrayInputStream(new byte[]{3}), attributes);
        directory.rebind("other/b", new ByteArrayInputStream(new byte[]{7, 8, 9}), attributes);
        String[] ids = {ResourceAttributes.CONTENT_LENGTH};
        assertEquals(1, ((ResourceAttributes) directory.getAttributes(file, ids)).getContentLength());
        assertEquals(3, ((ResourceAttributes) directory.getAttributes("other/b", ids)).getContentLength());
        assertArrayEquals(new byte[]{7, 8, 9}, Files.readAllBytes(root.resolve("other/b")));
        assertThrowsExactly(NamingException.class, () -> directory.getAttributes("missing"));
    }

    @Test void unsupportedDirectoryOperationsLeaveFileContentsUnchanged() throws Exception {
        DirContext directory = files;
        String path = "sample";
        Files.writeString(root.resolve(path), "data");
        Name name = new CompositeName(path);
        var attrs = new BasicAttributes("label", "new");
        var updates = new ModificationItem[]{new ModificationItem(DirContext.ADD_ATTRIBUTE, attrs.get("label"))};
        // GlassFish FileDirContext ignores modification requests, but rejects schema lookup.
        directory.modifyAttributes(name, updates);
        directory.modifyAttributes(path, updates);
        directory.modifyAttributes(name, DirContext.ADD_ATTRIBUTE, attrs);
        directory.modifyAttributes(path, DirContext.ADD_ATTRIBUTE, attrs);
        assertNull(directory.getAttributes(name).get("label"));
        assertThrows(OperationNotSupportedException.class, () -> directory.getSchema(name));
        assertThrows(OperationNotSupportedException.class, () -> directory.getSchema(path));
        assertThrows(OperationNotSupportedException.class, () -> directory.getSchemaClassDefinition(name));
        assertThrows(OperationNotSupportedException.class, () -> directory.getSchemaClassDefinition(path));
        assertEquals("data", Files.readString(root.resolve(path)));
    }
}
