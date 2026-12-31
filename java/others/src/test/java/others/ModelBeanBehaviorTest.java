// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.management.*;
import javax.management.modelmbean.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ModelBeanBehaviorTest {
    public static class Meter {
        private int value;
        public int getValue() { return value; }
        public void setValue(int value) { this.value = value; }
    }

    private DescriptorSupport operation(String method, String role) {
        return new DescriptorSupport(new String[]{"name", "descriptorType", "role"},
                new Object[]{method, "operation", role});
    }

    private ModelMBeanInfoSupport metadata() throws Exception {
        var get = Meter.class.getMethod("getValue");
        var set = Meter.class.getMethod("setValue", int.class);
        var getter = new ModelMBeanOperationInfo("Read", get, operation("getValue", "getter"));
        var setter = new ModelMBeanOperationInfo("Write", set, operation("setValue", "setter"));
        var descriptor = new DescriptorSupport();
        descriptor.setField("name", "Value");
        descriptor.setField("descriptorType", "attribute");
        descriptor.setField("getMethod", "getValue");
        descriptor.setField("setMethod", "setValue");
        var attribute = new ModelMBeanAttributeInfo("Value", "Reading", get, set, descriptor);
        var constructor = new ModelMBeanConstructorInfo("Create", Meter.class.getConstructor(),
                operation(Meter.class.getName(), "constructor"));
        var notification = new ModelMBeanNotificationInfo(new String[]{"meter.changed"},
                Notification.class.getName(), "Meter event");
        return new ModelMBeanInfoSupport(Meter.class.getName(), "Meter",
                new ModelMBeanAttributeInfo[]{attribute}, new ModelMBeanConstructorInfo[]{constructor},
                new ModelMBeanOperationInfo[]{getter, setter}, new ModelMBeanNotificationInfo[]{notification});
    }

    @Test void modelRoutesBulkUpdatesToResourceAndReportsChanges() throws Exception {
        var resource = new Meter();
        var bean = new RequiredModelMBean();
        ModelMBean api = bean;
        api.setModelMBeanInfo(metadata());
        api.setManagedResource(resource, "ObjectReference");
        var notices = new ArrayList<AttributeChangeNotification>();
        NotificationListener listener = (event, context) -> notices.add((AttributeChangeNotification) event);
        bean.addAttributeChangeNotificationListener(listener, "Value", null);
        var changes = new AttributeList();
        changes.add(new Attribute("Value", 7));
        changes.add(new Attribute("Missing", 8));
        assertEquals(List.of(new Attribute("Value", 7)), bean.setAttributes(changes));
        assertEquals(7, resource.getValue());
        assertEquals(List.of(new Attribute("Value", 7)), bean.getAttributes(new String[]{"Missing", "Value"}));
        assertEquals(1, notices.size());
        assertEquals(0, notices.getFirst().getOldValue());
        assertEquals(7, notices.getFirst().getNewValue());
        bean.removeAttributeChangeNotificationListener(listener, "Value");
        bean.sendAttributeChangeNotification(new Attribute("Value", 7), new Attribute("Value", 9));
        assertEquals(1, notices.size());
        assertEquals(7, resource.getValue());
    }

    @Test void notificationsStopAfterRemovalAndPersistenceIsUnsupported() throws Exception {
        var bean = new RequiredModelMBean(metadata());
        var messages = new ArrayList<String>();
        NotificationListener listener = (event, handback) -> messages.add(event.getMessage());
        bean.addNotificationListener(listener, null, null);
        bean.sendNotification("before");
        bean.removeNotificationListener(listener);
        bean.sendNotification("after");
        assertEquals(List.of("before"), messages);
        assertTrue(Arrays.stream(bean.getNotificationInfo()).flatMap(n -> Arrays.stream(n.getNotifTypes()))
                .anyMatch("meter.changed"::equals));
        assertInstanceOf(ServiceNotFoundException.class, assertThrows(MBeanException.class, bean::store).getCause());
        assertInstanceOf(ServiceNotFoundException.class, assertThrows(MBeanException.class, bean::load).getCause());
    }

    @Test void cloneCopiesBeanDescriptorButSharesAttributeInfo() throws Exception {
        var source = metadata();
        ModelMBeanInfo model = source;
        var copy = (ModelMBeanInfo) model.clone();
        var beanDescriptor = source.getMBeanDescriptor();
        beanDescriptor.setField("displayName", "Other");
        copy.setMBeanDescriptor(beanDescriptor);
        assertEquals("Other", copy.getMBeanDescriptor().getFieldValue("displayName"));
        assertNotEquals("Other", source.getMBeanDescriptor().getFieldValue("displayName"));
        var attr = (ModelMBeanAttributeInfo) copy.getAttributes()[0];
        var change = attr.getDescriptor();
        change.setField("displayName", "New value");
        copy.setDescriptors(new Descriptor[]{change});
        assertEquals("New value", copy.getAttribute("Value").getDescriptor().getFieldValue("displayName"));
        assertSame(source.getAttributes()[0], copy.getAttributes()[0]);
        assertEquals("New value", source.getAttribute("Value").getDescriptor().getFieldValue("displayName"));
        assertTrue(attr.toString().contains("Value"));
        var ctor = (ModelMBeanConstructorInfo) copy.getConstructors()[0];
        ctor.setDescriptor(operation(ctor.getName(), "constructor"));
        assertTrue(ctor.toString().contains(ctor.getName()));
        var operation = (ModelMBeanOperationInfo) copy.getOperations()[0];
        assertTrue(operation.toString().contains("getValue"));
        var event = new ModelMBeanNotificationInfo((ModelMBeanNotificationInfo) copy.getNotifications()[0]);
        var updated = event.getDescriptor();
        updated.setField("severity", "3");
        event.setDescriptor(updated);
        assertEquals("3", event.getDescriptor().getFieldValue("severity"));
        assertTrue(event.toString().contains("meter.changed"));
    }
}
