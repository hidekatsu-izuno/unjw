// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.management.*;
import javax.management.modelmbean.*;
import javax.management.relation.*;
import javax.management.timer.Timer;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JmxRegistrationTest {
    private final MBeanServer server = MBeanServerFactory.newMBeanServer();
    private final ObjectName name = new ObjectName("app:type=Service");

    JmxRegistrationTest() throws Exception {}

    static class Problems extends RoleStatus {
        Problems() { super(); }
        RoleUnresolved describe(String name, int result) {
            if (!isRoleStatus(result)) throw new IllegalArgumentException();
            return new RoleUnresolved(name, null, result);
        }
    }

    static class Threshold extends Query {
        Threshold() { super(); }
        QueryExp above(int limit) { return gt(attr("Value"), value(limit)); }
    }

    static class Scope extends QueryEval {
        Scope() { super(); }
        Set<ObjectName> select(MBeanServer server, QueryExp filter) throws Exception {
            var previous = getMBeanServer();
            setMBeanServer(server);
            try {
                Set<ObjectName> selected = new HashSet<>();
                for (var name : server.queryNames(new ObjectName("app:*"), null))
                    if (filter.apply(name)) selected.add(name);
                return selected;
            } finally { setMBeanServer(previous); }
        }
    }

    @Test void queryUsesTheBoundServerAndRestoresThePreviousScope() throws Exception {
        var other = MBeanServerFactory.newMBeanServer();
        server.registerMBean(new ManagedObjectTest.Counter(4), name);
        other.registerMBean(new ManagedObjectTest.Counter(5), name);
        var previous = QueryEval.getMBeanServer();
        var scope = new Scope();
        var filter = new Threshold().above(4);
        assertEquals(Set.of(), scope.select(server, filter));
        assertEquals(Set.of(name), scope.select(other, filter));
        assertSame(previous, QueryEval.getMBeanServer());
    }

    @Test void relationMapUpdatesRedirectReverseLookupsAndUnregistrationPurgesTheRelation() throws Exception {
        var service = new RelationService(true);
        assertEquals(name, service.preRegister(server, name));
        service.postRegister(true);
        service.isActive();
        var first = new ObjectName("app:type=Item,id=1");
        var next = new ObjectName("app:type=Item,id=2");
        server.registerMBean(new ManagedObjectTest.Counter(), first);
        server.registerMBean(new ManagedObjectTest.Counter(), next);
        var info = new RoleInfo("owner", ManagedObjectTest.Counter.class.getName(), true, true, 1, 1, "owner");
        service.createRelationType("entry", new RoleInfo[]{info});
        var problems = new Problems();
        var missing = problems.describe("absent", service.checkRoleReading("absent", "entry"));
        assertEquals(RoleStatus.NO_ROLE_WITH_NAME, missing.getProblemType());
        assertThrows(IllegalArgumentException.class,
                () -> problems.describe("owner", service.checkRoleReading("owner", "entry")));
        var roles = new RoleList();
        roles.add(new Role("owner", List.of(first)));
        service.createRelation("item", "entry", roles);
        var events = new ArrayList<String>();
        service.addNotificationListener((n, h) -> events.add(n.getType()), null, null);
        service.sendRelationCreationNotification("item");
        service.sendRelationRemovalNotification("item", List.of(first));
        assertTrue(service.hasRelation("item"));
        assertEquals(List.of(RelationNotification.RELATION_BASIC_CREATION,
                RelationNotification.RELATION_BASIC_REMOVAL), events);
        service.updateRoleMap("item", new Role("owner", List.of(next)), List.of(first));
        assertTrue(service.findReferencingRelations(first, null, null).isEmpty());
        assertEquals(Map.of("item", List.of("owner")), service.findReferencingRelations(next, null, null));
        service.updateRoleMap("item", new Role("owner", List.of(first)), List.of(next));
        service.handleNotification(new MBeanServerNotification(MBeanServerNotification.UNREGISTRATION_NOTIFICATION,
                MBeanServerDelegate.DELEGATE_NAME, 1, first), null);
        assertFalse(service.hasRelation("item"));
        assertEquals(3, events.size());
        service.preDeregister();
        service.postDeregister();
    }

    @Test void relationReadsRolesThroughTheServerSuppliedOnRegistration() throws Exception {
        var service = new RelationService(false);
        server.registerMBean(service, name);
        var id = new ObjectName("app:type=Relation");
        var member = new ObjectName("app:type=Item");
        server.registerMBean(new ManagedObjectTest.Counter(), member);
        var info = new RoleInfo("owner", ManagedObjectTest.Counter.class.getName());
        service.createRelationType("entry", new RoleInfo[]{info});
        var roles = new RoleList();
        roles.add(new Role("owner", List.of(member)));
        var relation = new RelationSupport("r", name, "entry", roles);
        assertEquals(id, relation.preRegister(server, id));
        relation.postRegister(true);
        assertEquals(List.of(member), relation.getRole("owner"));
        assertThrows(RoleNotFoundException.class, () -> relation.getRole("missing"));
        relation.preDeregister();
        relation.postDeregister();
    }

    @Test void registeredModelRejectsReplacementUntilDeregistered() throws Exception {
        class Model extends RequiredModelMBean {
            Model() throws Exception { super(); }
            Class<?> lookup(String type) throws Exception { return super.getClassLoaderRepository().loadClass(type); }
        }
        var model = new Model();
        var constructor = new ModelMBeanConstructorInfo("Example", "create", new MBeanParameterInfo[0],
                new DescriptorSupport("name=Example", "descriptorType=operation", "role=constructor"));
        var metadata = new ModelMBeanInfoSupport("Example", "sample", null,
                new ModelMBeanConstructorInfo[]{constructor}, null, null);
        assertEquals(name, model.preRegister(server, name));
        model.postRegister(true);
        assertSame(String.class, model.lookup("java.lang.String"));
        assertThrows(RuntimeOperationsException.class, () -> model.setModelMBeanInfo(metadata));
        model.preDeregister();
        model.postDeregister();
        model.setModelMBeanInfo(metadata);
        assertEquals("Example", model.getMBeanInfo().getConstructors()[0].getName());
    }

    @Test void deregisteringTimerStopsDeliveryWithoutDiscardingSchedule() throws Exception {
        var timer = new Timer();
        assertEquals(name, timer.preRegister(server, name));
        timer.postRegister(true);
        var id = timer.addNotification("scheduled", "future", null, new Date(System.currentTimeMillis() + 3600000));
        timer.start();
        try {
            assertTrue(timer.isActive());
            timer.preDeregister();
            timer.postDeregister();
            assertFalse(timer.isActive());
            assertEquals(List.of(id), timer.getAllNotificationIDs());
        } finally {
            timer.stop();
        }
    }
}
