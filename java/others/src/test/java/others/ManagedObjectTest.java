// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.reflect.Proxy;
import java.util.*;
import javax.management.*;
import javax.management.relation.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ManagedObjectTest {
    public interface CounterMBean {
        int getValue();
        void setValue(int value);
        int add(int amount);
    }

    public static class Counter extends StandardMBean implements CounterMBean {
        private int value;

        public Counter() { this(0); }
        public Counter(int initial) {
            super(CounterMBean.class, false);
            value = initial;
        }

        public int getValue() { return value; }
        public void setValue(int value) { this.value = value; }
        public int add(int amount) { return value += amount; }

        void checkMetadata() {
            MBeanInfo info = getMBeanInfo();
            assertSame(info, getCachedMBeanInfo());
            assertEquals(Counter.class.getName(), getClassName(info));
            assertEquals(info.getDescription(), getDescription(info));
            MBeanAttributeInfo attribute = info.getAttributes()[0];
            assertEquals("Value", attribute.getName());
            assertEquals(attribute.getDescription(), getDescription(attribute));
            assertEquals(attribute.getDescription(), getDescription((MBeanFeatureInfo) attribute));
            MBeanOperationInfo operation = info.getOperations()[0];
            assertEquals("add", operation.getName());
            assertEquals(operation.getDescription(), getDescription(operation));
            MBeanParameterInfo arg = operation.getSignature()[0];
            assertEquals(arg.getDescription(), getDescription(operation, arg, 0));
            assertEquals(arg.getName(), getParameterName(operation, arg, 0));
            MBeanConstructorInfo ctor = Arrays.stream(getConstructors(info.getConstructors(), this))
                    .filter(c -> c.getSignature().length == 1).findFirst().orElseThrow();
            assertEquals(ctor.getDescription(), getDescription(ctor));
            MBeanParameterInfo initial = ctor.getSignature()[0];
            assertEquals(initial.getName(), getParameterName(ctor, initial, 0));
            assertEquals(initial.getDescription(), getDescription(ctor, initial, 0));
            cacheMBeanInfo(null);
            assertNull(getCachedMBeanInfo());
            assertEquals(info, getMBeanInfo());
        }
    }

    private final MBeanServer server = MBeanServerFactory.newMBeanServer();

    @Test
    void remoteViewRoutesReadsWritesAndInvocationsToARegisteredBean() throws Exception {
        ObjectName name = new ObjectName("sample:type=Counter");
        MBeanServerConnection client = server;
        server.registerMBean(new Counter(4), name);
        assertEquals(name, client.getObjectInstance(name).getObjectName());
        assertTrue(client.isInstanceOf(name, Counter.class.getName()));
        assertEquals(1, client.queryMBeans(new ObjectName("sample:*"), null).size());
        assertTrue(Arrays.asList(client.getDomains()).contains("sample"));
        assertEquals("Value", client.getMBeanInfo(name).getAttributes()[0].getName());
        AttributeList changes = new AttributeList();
        changes.add(new Attribute("Value", 8));
        changes.add(new Attribute("Missing", 2));
        assertEquals(List.of(new Attribute("Value", 8)), client.setAttributes(name, changes));
        var handler = new MBeanServerInvocationHandler(client, name);
        CounterMBean proxy = (CounterMBean) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{CounterMBean.class}, handler);
        assertEquals(8, proxy.getValue());
        assertEquals(11, proxy.add(3));
        var second = new MBeanServerInvocationHandler(client, name, false);
        CounterMBean other = (CounterMBean) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{CounterMBean.class}, second);
        assertEquals(11, other.getValue());
        server.unregisterMBean(name);
        assertThrows(InstanceNotFoundException.class, () -> client.getObjectInstance(name));
    }

    @Test
    void standardBeanCachesMetadataAndPropagatesBulkUpdates() throws Exception {
        Counter bean = new Counter();
        bean.checkMetadata();
        StandardMBean view = new StandardMBean(bean, CounterMBean.class, false);
        ObjectName name = new ObjectName("sample:type=View");
        assertEquals(name, view.preRegister(server, name));
        view.postRegister(true);
        AttributeList changes = new AttributeList();
        changes.add(new Attribute("Value", 14));
        assertEquals(changes, view.setAttributes(changes));
        assertEquals(14, bean.getValue());
        view.preDeregister();
        view.postDeregister();
    }

    @Test
    void delegateReportsTheSameVersionAsTheServer() throws Exception {
        MBeanServerDelegate delegate = new MBeanServerDelegate();
        ObjectName name = MBeanServerDelegate.DELEGATE_NAME;
        assertEquals(delegate.getImplementationName(), server.getAttribute(name, "ImplementationName"));
        assertEquals(delegate.getImplementationVendor(), server.getAttribute(name, "ImplementationVendor"));
        assertEquals(delegate.getImplementationVersion(), server.getAttribute(name, "ImplementationVersion"));
        assertEquals(delegate.getSpecificationName(), server.getAttribute(name, "SpecificationName"));
        assertEquals(delegate.getSpecificationVendor(), server.getAttribute(name, "SpecificationVendor"));
        assertEquals(delegate.getSpecificationVersion(), server.getAttribute(name, "SpecificationVersion"));
    }

    @Test
    void relationServiceChecksRoleCardinalityAndTracksReferences() throws Exception {
        RelationService service = new RelationService(false);
        assertThrows(RelationServiceNotRegisteredException.class, service::isActive);
        ObjectName name = new ObjectName("sample:type=Relations");
        server.registerMBean(service, name);
        service.isActive();
        assertFalse(service.getPurgeFlag());
        service.setPurgeFlag(true);
        assertTrue(service.getPurgeFlag());
        ObjectName bean = new ObjectName("sample:type=Counter");
        server.registerMBean(new Counter(), bean);
        RoleInfo role = new RoleInfo("counter", Counter.class.getName(), true, true, 1, 1, "single");
        service.addRelationType(new RelationTypeSupport("ownership", new RoleInfo[]{role}));
        assertEquals(List.of("ownership"), service.getAllRelationTypeNames());
        assertEquals(1, service.getRoleInfos("ownership").size());
        assertEquals(1, service.getRoleInfo("ownership", "counter").getMaxDegree());
        assertEquals(0, service.checkRoleReading("counter", "ownership"));
        assertEquals(RoleStatus.NO_ROLE_WITH_NAME, service.checkRoleReading("absent", "ownership"));
        assertEquals(RoleStatus.LESS_THAN_MIN_ROLE_DEGREE,
                service.checkRoleWriting(new Role("counter", List.of()), "ownership", true));
        RoleList roles = new RoleList();
        roles.add(new Role("counter", List.of(bean)));
        service.createRelation("row", "ownership", roles);
        assertEquals(List.of("row"), service.findRelationsOfType("ownership"));
        assertNull(service.isRelationMBean("row"));
        assertNull(service.isRelation(bean));
        assertTrue(service.findAssociatedMBeans(bean, "ownership", "counter").isEmpty());
        RelationSupport local = new RelationSupport("copy", name, server, "ownership", roles);
        assertEquals("copy", local.getRelationId());
        assertEquals(name, local.getRelationServiceName());
        assertEquals("ownership", local.getRelationTypeName());
        assertEquals(1, local.getRoleCardinality("counter"));
        assertEquals(List.of("counter"), local.getReferencedMBeans().get(bean));
        assertEquals(1, local.getAllRoles().getRoles().size());
        assertEquals(1, local.getRoles(new String[]{"counter"}).getRoles().size());
        service.removeRelationType("ownership");
        assertFalse(service.hasRelation("row"));
        server.unregisterMBean(name);
    }

    @Test
    void registeredRelationUpdatesReferencesAndReportsRejectedRoles() throws Exception {
        var service = new RelationService(false);
        var name = new ObjectName("sample:type=Relations");
        server.registerMBean(service, name);
        var bean = new ObjectName("sample:type=Counter");
        server.registerMBean(new Counter(), bean);
        var info = new RoleInfo("members", Counter.class.getName(), true, true, 0, 1, null);
        service.createRelationType("group", new RoleInfo[]{info});
        var relation = new RelationSupport("g", name, "group", null);
        var group = new ObjectName("sample:type=Group");
        server.registerMBean(relation, group);
        service.addRelation(group);
        assertTrue(relation.isInRelationService());
        var input = new RoleList();
        input.add(0, (Object) new Role("members", List.of(bean)));
        input.add(new Role("unknown", List.of()));
        var result = relation.setRoles(input);
        assertEquals(List.of(bean), result.getRoles().asList().getFirst().getRoleValue());
        assertEquals(RoleStatus.NO_ROLE_WITH_NAME,
                result.getRolesUnresolved().asList().getFirst().getProblemType());
        assertEquals(Map.of("g", List.of("members")), service.findReferencingRelations(bean, null, null));
        relation.handleMBeanUnregistration(bean, "members");
        assertTrue(service.findReferencingRelations(bean, null, null).isEmpty());
        assertEquals(0, relation.getRoleCardinality("members"));
        service.removeRelation("g");
        assertFalse(service.hasRelation("g"));
        // JDK 25 keeps the independently registered MBean and its management flag.
        assertTrue(server.isRegistered(group));
        assertTrue(relation.isInRelationService());
        relation.setRelationServiceManagementFlag(false);
        assertFalse(relation.isInRelationService());
    }

    @Test
    void explicitNotificationsCarryRoleDeltasWithoutMutatingTheRelation() throws Exception {
        var service = new RelationService(false);
        var name = new ObjectName("sample:type=Relations");
        server.registerMBean(service, name);
        var info = new RoleInfo("members", Counter.class.getName(), true, true, 0, 1, null);
        service.createRelationType("group", new RoleInfo[]{info});
        service.createRelation("g", "group", new RoleList());
        var events = new ArrayList<RelationNotification>();
        service.addNotificationListener((event, data) -> events.add((RelationNotification) event), null, null);
        RelationServiceMBean remote = JMX.newMBeanProxy(server, name, RelationServiceMBean.class);
        remote.setPurgeFlag(true);
        assertTrue(service.getPurgeFlag());
        var previous = List.of(new ObjectName("sample:type=Counter"));
        remote.sendRelationCreationNotification("g");
        service.sendRoleUpdateNotification("g", new Role("members", List.of()), previous);
        remote.sendRelationRemovalNotification("g", previous);
        assertEquals(List.of(RelationNotification.RELATION_BASIC_CREATION,
                RelationNotification.RELATION_BASIC_UPDATE, RelationNotification.RELATION_BASIC_REMOVAL),
                events.stream().map(Notification::getType).toList());
        assertEquals(previous, events.get(1).getOldRoleValue());
        assertTrue(events.get(1).getNewRoleValue().isEmpty());
        assertEquals(previous, events.get(2).getMBeansToUnregister());
        assertTrue(service.hasRelation("g"));
    }

    @Test
    void typedUnresolvedRolesRejectWrongElementsWithoutChangingOrder() {
        var roles = new RoleUnresolvedList(2);
        var missing = new RoleUnresolved("missing", null, RoleStatus.NO_ROLE_WITH_NAME);
        var hidden = new RoleUnresolved("hidden", null, RoleStatus.ROLE_NOT_READABLE);
        roles.add(0, hidden);
        roles.add(0, (Object) missing);
        assertEquals(List.of(missing, hidden), roles.asList());
        assertThrows(IllegalArgumentException.class, () -> roles.add(1, "wrong"));
        assertEquals(List.of(missing, hidden), roles.asList());
    }
}
