// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.List;
import java.util.Map;
import java.util.Set;
import javax.management.MBeanOperationInfo;
import javax.management.openmbean.*;
import org.junit.jupiter.api.Test;
import static javax.management.openmbean.SimpleType.*;
import static org.junit.jupiter.api.Assertions.*;

class OpenDataBehaviorTest {
    private static CompositeType rowType() throws OpenDataException {
        return new CompositeType("Item", "An item", new String[]{"id", "name"},
                new String[]{"Identifier", "Label"}, new OpenType<?>[]{INTEGER, STRING});
    }

    @Test
    void compositeValuesUseNamesInsteadOfInputOrder() throws Exception {
        var type = rowType();
        var row = new CompositeDataSupport(type, Map.of("id", 7, "name", "sample"));
        CompositeData reordered = new CompositeDataSupport(type, new String[]{"name", "id"}, new Object[]{"sample", 7});
        assertTrue(row.equals(reordered));
        assertEquals(row.hashCode(), reordered.hashCode());
        assertEquals(7, row.get("id"));
        assertTrue(row.containsKey("name"));
        assertTrue(row.containsValue("sample"));
        assertFalse(row.containsKey("sample"));
        assertThrows(InvalidKeyException.class, () -> row.get("missing"));
        assertEquals(row.toString(), reordered.toString());
        assertTrue(row.toString().contains("sample"));
        assertTrue(type.toString().contains("Item"));
        assertThrows(OpenDataException.class,
                () -> new CompositeDataSupport(type, Map.of("id", "wrong", "name", "label")));
    }

    @Test
    void tableIndexComesFromTheRowEvenThroughMapOperations() throws Exception {
        var type = new TabularType("Items", "All items", rowType(), new String[]{"id"});
        var table = new TabularDataSupport(type);
        TabularData view = table;
        var row = new CompositeDataSupport(rowType(), Map.of("id", 7, "name", "first"));
        var next = new CompositeDataSupport(rowType(), Map.of("id", 8, "name", "second"));
        assertTrue(view.isEmpty());
        assertSame(type, table.getTabularType());
        assertArrayEquals(new Object[]{7}, table.calculateIndex(row));
        table.put("ignored", row);
        assertTrue(table.containsKey(new Object[]{7}));
        assertTrue(table.containsKey((Object) new Object[]{7}));
        assertFalse(table.containsKey("ignored"));
        assertTrue(table.containsValue(row));
        assertTrue(table.containsValue((Object) row));
        assertSame(row, table.get((Object) new Object[]{7}));
        assertThrows(KeyAlreadyExistsException.class, () -> table.put("other", row));
        table.putAll(Map.of("ignored", next));
        assertEquals(2, table.size());
        assertTrue(table.values().containsAll(List.of(row, next)));
        assertEquals(2, table.entrySet().size());
        assertTrue(type.toString().contains("Items"));
        assertEquals(table.toString(), view.toString());
        assertSame(row, table.remove((Object) new Object[]{7}));
        assertEquals(1, table.size());
    }

    @Test
    void rangeAndLegalValueRestrictionsValidateDefaults() throws Exception {
        var count = new OpenMBeanAttributeInfoSupport("Count", "Item count", INTEGER, true, true, false, 2, 0, 4);
        assertSame(INTEGER, count.getOpenType());
        assertEquals(0, count.getMinValue());
        assertEquals(4, count.getMaxValue());
        assertTrue(count.hasMinValue());
        assertTrue(count.hasMaxValue());
        assertTrue(count.hasDefaultValue());
        assertFalse(count.hasLegalValues());
        assertTrue(count.isValue(4));
        assertFalse(count.isValue(5));
        assertThrows(OpenDataException.class,
                () -> new OpenMBeanAttributeInfoSupport("Count", "Count", INTEGER, true, true, false, 5, 0, 4));
        OpenMBeanAttributeInfo plain = new OpenMBeanAttributeInfoSupport("Count", "Count", INTEGER, true, true, false, 2);
        assertFalse(plain.equals(count));
        OpenMBeanAttributeInfo duplicate = new OpenMBeanAttributeInfoSupport("Count", "Count", INTEGER, true, true, false, 2, 0, 4);
        assertTrue(duplicate.equals(count));
        assertEquals(count.hashCode(), duplicate.hashCode());
        assertTrue(duplicate.toString().contains("Count"));
        assertTrue(count.toString().contains("Count"));
        var option = new OpenMBeanParameterInfoSupport("mode", "Mode", STRING, "A", new String[]{"A", "B"});
        assertSame(STRING, option.getOpenType());
        assertEquals(Set.of("A", "B"), option.getLegalValues());
        assertTrue(option.hasDefaultValue());
        assertTrue(option.hasLegalValues());
        assertFalse(option.hasMinValue());
        assertFalse(option.hasMaxValue());
        assertFalse(option.isValue("C"));
        OpenMBeanParameterInfo other = new OpenMBeanParameterInfoSupport("mode", "Mode", STRING, "A", new String[]{"B", "A"});
        assertTrue(other.equals(option));
        assertEquals(option.hashCode(), other.hashCode());
        assertTrue(option.toString().contains("mode"));
        assertTrue(other.toString().contains("mode"));
    }

    @Test
    void metadataKeepsConstructorAndOperationSignatures() {
        var args = new OpenMBeanParameterInfo[]{new OpenMBeanParameterInfoSupport("name", "Name", STRING)};
        var constructor = new OpenMBeanConstructorInfoSupport("Item", "Build", args);
        var operation = new OpenMBeanOperationInfoSupport("find", "Find", args, INTEGER, MBeanOperationInfo.INFO);
        var model = new OpenMBeanInfoSupport("Items", "Catalog", null,
                new OpenMBeanConstructorInfo[]{constructor}, new OpenMBeanOperationInfo[]{operation}, null);
        OpenMBeanInfo api = model;
        assertEquals("Catalog", api.getDescription());
        assertEquals(1, api.getOperations().length);
        OpenMBeanOperationInfo found = (OpenMBeanOperationInfo) api.getOperations()[0];
        OpenMBeanConstructorInfo create = (OpenMBeanConstructorInfo) api.getConstructors()[0];
        assertEquals("Item", create.getName());
        assertEquals("Build", create.getDescription());
        assertEquals("find", found.getName());
        assertTrue(create.toString().contains("Item"));
        assertTrue(found.toString().contains("find"));
        assertTrue(operation.equals(found));
        assertTrue(constructor.equals(create));
        assertEquals(operation.hashCode(), found.hashCode());
        assertEquals(constructor.hashCode(), create.hashCode());
        assertTrue(operation.toString().contains("find"));
        assertTrue(constructor.toString().contains("Item"));
        assertEquals(model.toString(), api.toString());
    }
}
