// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.el.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ExpressionResolverTest {
    private final ExpressionFactory factory = ExpressionFactory.newInstance();
    private final ELContext context = new StandardELContext(factory);

    @Test
    void arrayIndexesAreCoercedAndChecked() {
        String[] data = {"a", "b"};
        var arrays = new ArrayELResolver();
        assertNotNull(arrays.getCommonPropertyType(context, data));
        assertEquals(String.class, arrays.getType(context, data, 0));
        assertEquals("b", arrays.getValue(context, data, "1"));
        assertTrue(context.isPropertyResolved());
        assertNull(arrays.getValue(context, data, 2));
        assertFalse(arrays.isReadOnly(context, data, 0));
        assertTrue(new ArrayELResolver(true).isReadOnly(context, data, 1));
    }

    @Test
    void listAndMapWritesRespectReadOnlyMode() {
        var data = new ArrayList<>(List.of("a", "b"));
        var lists = new ListELResolver(false);
        assertNotNull(lists.getCommonPropertyType(context, data));
        assertEquals(Object.class, lists.getType(context, data, 0));
        assertFalse(lists.isReadOnly(context, data, 1));
        lists.setValue(context, data, "1", "changed");
        assertEquals("changed", lists.getValue(context, data, 1));
        assertEquals(List.of("a", "changed"), data);
        assertThrows(PropertyNotWritableException.class,
                () -> new ListELResolver(true).setValue(context, data, 0, "bad"));
        var map = new HashMap<>(Map.of("a", 1));
        var maps = new MapELResolver();
        assertEquals(Object.class, maps.getCommonPropertyType(context, map));
        assertEquals(Object.class, maps.getType(context, map, "a"));
        assertEquals(1, maps.getValue(context, map, "a"));
        assertFalse(maps.isReadOnly(context, map, "a"));
        assertNull(maps.getValue(context, map, "missing"));
        assertTrue(context.isPropertyResolved());
    }

    public record Entry(String label) {}

    @Test
    void recordAccessorsAreReadOnly() {
        var record = new RecordELResolver();
        Entry entry = new Entry("sample");
        assertEquals(Object.class, record.getCommonPropertyType(context, entry));
        assertEquals("sample", record.getValue(context, entry, "label"));
        assertTrue(record.isReadOnly(context, entry, "label"));
        assertNull(record.getType(context, entry, "label"));
        assertThrows(PropertyNotWritableException.class, () -> record.setValue(context, entry, "label", "new"));
    }

    @Test
    void optionalResolutionUnwrapsValuesAndHandlesAbsence() {
        var resolver = new OptionalELResolver();
        var value = Optional.of("sample");
        assertEquals(Object.class, resolver.getCommonPropertyType(context, value));
        assertTrue(resolver.isReadOnly(context, value, "length"));
        assertNull(resolver.getType(context, value, "length"));
        assertEquals("sample", resolver.getValue(context, value, null));
        assertEquals("sample", resolver.convertToType(context, value, String.class));
        assertNull(resolver.getValue(context, Optional.empty(), "name"));
        assertNull(resolver.invoke(context, Optional.empty(), "length", new Class<?>[0], new Object[0]));
        assertThrows(PropertyNotWritableException.class, () -> resolver.setValue(context, value, "length", 2));
    }

    public static class Item {
        private int count = 7;
        public int getCount() { return count; }
        public void setCount(int count) { this.count = count; }
        public int add(int amount) { return count += amount; }
    }

    @Test
    void compositeDispatchesToTheResolverThatRecognizesTheBase() {
        Item item = new Item();
        var beans = new BeanELResolver();
        assertEquals(Object.class, beans.getCommonPropertyType(context, item));
        assertEquals(int.class, beans.getType(context, item, "count"));
        assertFalse(beans.isReadOnly(context, item, "count"));
        assertEquals(10, beans.invoke(context, item, "add", new Class<?>[]{int.class}, new Object[]{3}));
        var chain = new CompositeELResolver();
        chain.add(new ArrayELResolver());
        chain.add(beans);
        assertEquals(8, chain.invoke(context, item, "add", new Class<?>[]{int.class}, new Object[]{-2}));
        assertEquals(8, item.getCount());
    }

    @Test
    void beanNameResolutionUpdatesOnlyTheTopLevelBinding() {
        var values = new HashMap<String, Object>(Map.of("item", "before"));
        class Names extends BeanNameResolver {
            Names() { super(); }
            public boolean isNameResolved(String name) { return values.containsKey(name); }
            public Object getBean(String name) { return values.get(name); }
            public boolean isReadOnly(String name) { return false; }
            public void setBeanValue(String name, Object value) { values.put(name, value); }
        }
        var resolver = new BeanNameELResolver(new Names());
        assertEquals(String.class, resolver.getCommonPropertyType(context, null));
        assertEquals(String.class, resolver.getType(context, null, "item"));
        assertFalse(resolver.isReadOnly(context, null, "item"));
        resolver.setValue(context, null, "item", "after");
        assertEquals("after", resolver.getValue(context, null, "item"));
        assertEquals("after", values.get("item"));
        context.setPropertyResolved(false);
        assertNull(resolver.getValue(context, values, "item"));
        assertFalse(context.isPropertyResolved());
    }

    @Test
    void bundleLookupReportsMissingKeysAndRejectsWrites() {
        var bundle = new ListResourceBundle() {
            protected Object[][] getContents() { return new Object[][]{{"label", "hello"}}; }
        };
        var resolver = new ResourceBundleELResolver();
        assertEquals(String.class, resolver.getCommonPropertyType(context, bundle));
        assertNull(resolver.getType(context, bundle, "label"));
        assertEquals("hello", resolver.getValue(context, bundle, "label"));
        assertEquals("???missing???", resolver.getValue(context, bundle, "missing"));
        assertTrue(resolver.isReadOnly(context, bundle, "label"));
        assertThrows(PropertyNotWritableException.class, () -> resolver.setValue(context, bundle, "label", "new"));
    }

    @Test
    void staticMembersAreReadOnlyAndMethodsCanBeCalled() {
        var resolver = new StaticFieldELResolver();
        var type = new ELClass(Integer.class);
        assertEquals(String.class, resolver.getCommonPropertyType(context, type));
        assertNull(resolver.getType(context, type, "MAX_VALUE"));
        assertEquals(Integer.MAX_VALUE, resolver.getValue(context, type, "MAX_VALUE"));
        assertTrue(resolver.isReadOnly(context, type, "MAX_VALUE"));
        assertThrows(PropertyNotWritableException.class, () -> resolver.setValue(context, type, "MAX_VALUE", 1));
        assertEquals(42, resolver.invoke(context, type, "parseInt", new Class<?>[]{String.class}, new Object[]{"42"}));
    }
}
