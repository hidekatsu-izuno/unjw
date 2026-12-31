// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class ManagementScenarioTest {

    @Test
    void caseAttributeEquals44683() throws Exception {
        javax.management.Attribute value = new javax.management.Attribute("Name","value");
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseAttributeToString44685() throws Exception {
        javax.management.Attribute value = new javax.management.Attribute("Name","value");
        assertEquals("Name = value", value.toString());
    }

    @Test
    void caseAttributeListAddAll44713() throws Exception {
        javax.management.AttributeList value = new javax.management.AttributeList(List.of(new javax.management.Attribute("Name","value")));
        assertEquals(false, value.addAll(java.util.List.of()));
    }

    @Test
    void caseAttributeListAddAll44714() throws Exception {
        javax.management.AttributeList value = new javax.management.AttributeList(List.of(new javax.management.Attribute("Name","value")));
        assertEquals(false, value.addAll(1, java.util.List.of()));
    }

    @Test
    void caseAttributeListSet44715() throws Exception {
        javax.management.AttributeList value = new javax.management.AttributeList(List.of(new javax.management.Attribute("Name","value")));
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.set(1, "one"));
    }

    @Test
    void caseImmutableDescriptorGetFieldValue44774() throws Exception {
        javax.management.ImmutableDescriptor value = new javax.management.ImmutableDescriptor("name=sample");
        assertNull(value.getFieldValue("one"));
    }

    @Test
    void caseImmutableDescriptorGetFieldValues44776() throws Exception {
        javax.management.ImmutableDescriptor value = new javax.management.ImmutableDescriptor("name=sample");
        assertEquals("[[null, null, null]]", java.util.Arrays.deepToString(new Object[]{value.getFieldValues(new java.lang.String[]{"one", "one", "one"})}));
    }

    @Test
    void caseImmutableDescriptorGetFieldNames44777() throws Exception {
        javax.management.ImmutableDescriptor value = new javax.management.ImmutableDescriptor("name=sample");
        assertEquals("[[name]]", java.util.Arrays.deepToString(new Object[]{value.getFieldNames()}));
    }

    @Test
    void caseImmutableDescriptorToString44780() throws Exception {
        javax.management.ImmutableDescriptor value = new javax.management.ImmutableDescriptor("name=sample");
        assertEquals("{name=sample}", value.toString());
    }

    @Test
    void caseImmutableDescriptorIsValid44781() throws Exception {
        javax.management.ImmutableDescriptor value = new javax.management.ImmutableDescriptor("name=sample");
        assertEquals(true, value.isValid());
    }

    @Test
    void caseMBeanAttributeInfoToString44833() throws Exception {
        javax.management.MBeanAttributeInfo value = new javax.management.MBeanAttributeInfo("name","int","count",true,false,false);
        assertEquals("javax.management.MBeanAttributeInfo[description=count, name=name, type=int, read-only, descriptor={}]", value.toString());
    }

    @Test
    void caseMBeanAttributeInfoEquals44834() throws Exception {
        javax.management.MBeanAttributeInfo value = new javax.management.MBeanAttributeInfo("name","int","count",true,false,false);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseMBeanFeatureInfoEquals44858() throws Exception {
        javax.management.MBeanFeatureInfo value = new javax.management.MBeanFeatureInfo("name","description");
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseMBeanParameterInfoToString44902() throws Exception {
        javax.management.MBeanParameterInfo value = new javax.management.MBeanParameterInfo("value","int","count");
        assertEquals("javax.management.MBeanParameterInfo[description=count, name=value, type=int, descriptor={}]", value.toString());
    }

    @Test
    void caseMBeanParameterInfoEquals44903() throws Exception {
        javax.management.MBeanParameterInfo value = new javax.management.MBeanParameterInfo("value","int","count");
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseMBeanServerNotificationToString45031() throws Exception {
        javax.management.MBeanServerNotification value = new javax.management.MBeanServerNotification("event","source",2,new javax.management.ObjectName("example:type=Sample"));
        assertEquals("javax.management.MBeanServerNotification[source=source][type=event][message=][mbeanName=example:type=Sample]", value.toString());
    }

    @Test
    void caseNotificationFilterSupportIsNotificationEnabled45087() throws Exception {
        javax.management.NotificationFilterSupport value = new javax.management.NotificationFilterSupport();
        assertEquals(false, value.isNotificationEnabled(new javax.management.Notification("event","source",2,100L,"message")));
    }

    @Test
    void caseObjectNameIsPropertyPattern45113() throws Exception {
        javax.management.ObjectName value = new javax.management.ObjectName("example:type=Sample,name=one");
        assertEquals(false, value.isPropertyPattern());
    }

    @Test
    void caseDescriptorSupportToString45288() throws Exception {
        javax.management.modelmbean.DescriptorSupport value = new javax.management.modelmbean.DescriptorSupport("name=sample","descriptorType=attribute");
        assertEquals("descriptorType=attribute, name=sample", value.toString());
    }

    @Test
    void caseCounterMonitorMBeanGetDerivedGauge45429() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertNull(value.getDerivedGauge());
    }

    @Test
    void caseCounterMonitorMBeanGetDerivedGaugeTimeStamp45430() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp());
    }

    @Test
    void caseCounterMonitorMBeanGetThreshold45431() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertNull(value.getThreshold());
    }

    @Test
    void caseCounterMonitorMBeanSetThreshold45432() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setThreshold(Integer.valueOf(5));
        assertNull(value.getThreshold());
    }

    @Test
    void caseCounterMonitorMBeanGetDerivedGauge45433() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertNull(value.getDerivedGauge(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseCounterMonitorMBeanGetDerivedGaugeTimeStamp45434() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseCounterMonitorMBeanGetThreshold45435() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertNull(value.getThreshold(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseCounterMonitorMBeanGetInitThreshold45436() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(0, value.getInitThreshold());
    }

    @Test
    void caseCounterMonitorMBeanSetInitThreshold45437() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setInitThreshold(Integer.valueOf(5));
        assertEquals(5, value.getInitThreshold());
    }

    @Test
    void caseCounterMonitorMBeanGetOffset45438() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(0, value.getOffset());
    }

    @Test
    void caseCounterMonitorMBeanSetOffset45439() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setOffset(Integer.valueOf(5));
        assertEquals(5, value.getOffset());
    }

    @Test
    void caseCounterMonitorMBeanGetModulus45440() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(0, value.getModulus());
    }

    @Test
    void caseCounterMonitorMBeanSetModulus45441() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setModulus(Integer.valueOf(5));
        assertEquals(5, value.getModulus());
    }

    @Test
    void caseCounterMonitorMBeanGetNotify45442() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(false, value.getNotify());
    }

    @Test
    void caseCounterMonitorMBeanSetNotify45443() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setNotify(true);
        assertEquals(true, value.getNotify());
    }

    @Test
    void caseCounterMonitorMBeanGetDifferenceMode45444() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(false, value.getDifferenceMode());
    }

    @Test
    void caseCounterMonitorMBeanSetDifferenceMode45445() throws Exception {
        javax.management.monitor.CounterMonitorMBean value = new javax.management.monitor.CounterMonitor();
            value.setDifferenceMode(true);
        assertEquals(true, value.getDifferenceMode());
    }

    @Test
    void caseGaugeMonitorMBeanGetDerivedGauge45465() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertNull(value.getDerivedGauge());
    }

    @Test
    void caseGaugeMonitorMBeanGetDerivedGaugeTimeStamp45466() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp());
    }

    @Test
    void caseGaugeMonitorMBeanGetDerivedGauge45467() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertNull(value.getDerivedGauge(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseGaugeMonitorMBeanGetDerivedGaugeTimeStamp45468() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseGaugeMonitorMBeanGetHighThreshold45469() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(0, value.getHighThreshold());
    }

    @Test
    void caseGaugeMonitorMBeanGetLowThreshold45470() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(0, value.getLowThreshold());
    }

    @Test
    void caseGaugeMonitorMBeanGetNotifyHigh45472() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(false, value.getNotifyHigh());
    }

    @Test
    void caseGaugeMonitorMBeanSetNotifyHigh45473() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
            value.setNotifyHigh(true);
        assertEquals(true, value.getNotifyHigh());
    }

    @Test
    void caseGaugeMonitorMBeanGetNotifyLow45474() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(false, value.getNotifyLow());
    }

    @Test
    void caseGaugeMonitorMBeanSetNotifyLow45475() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
            value.setNotifyLow(true);
        assertEquals(true, value.getNotifyLow());
    }

    @Test
    void caseGaugeMonitorMBeanGetDifferenceMode45476() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
        assertEquals(false, value.getDifferenceMode());
    }

    @Test
    void caseGaugeMonitorMBeanSetDifferenceMode45477() throws Exception {
        javax.management.monitor.GaugeMonitorMBean value = new javax.management.monitor.GaugeMonitor();
            value.setDifferenceMode(true);
        assertEquals(true, value.getDifferenceMode());
    }

    @Test
    void caseMonitorMBeanIsActive45521() throws Exception {
        javax.management.monitor.MonitorMBean value = new javax.management.monitor.CounterMonitor();
        assertEquals(false, value.isActive());
    }

    @Test
    void caseStringMonitorMBeanGetDerivedGauge45556() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertNull(value.getDerivedGauge());
    }

    @Test
    void caseStringMonitorMBeanGetDerivedGaugeTimeStamp45557() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp());
    }

    @Test
    void caseStringMonitorMBeanGetDerivedGauge45558() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertNull(value.getDerivedGauge(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseStringMonitorMBeanGetDerivedGaugeTimeStamp45559() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertEquals(0L, value.getDerivedGaugeTimeStamp(new javax.management.ObjectName("example:type=Sample,name=one")));
    }

    @Test
    void caseStringMonitorMBeanGetStringToCompare45560() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertEquals("", value.getStringToCompare());
    }

    @Test
    void caseStringMonitorMBeanSetStringToCompare45561() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
            value.setStringToCompare("one");
        assertEquals("one", value.getStringToCompare());
    }

    @Test
    void caseStringMonitorMBeanGetNotifyMatch45562() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertEquals(false, value.getNotifyMatch());
    }

    @Test
    void caseStringMonitorMBeanSetNotifyMatch45563() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
            value.setNotifyMatch(true);
        assertEquals(true, value.getNotifyMatch());
    }

    @Test
    void caseStringMonitorMBeanGetNotifyDiffer45564() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
        assertEquals(false, value.getNotifyDiffer());
    }

    @Test
    void caseStringMonitorMBeanSetNotifyDiffer45565() throws Exception {
        javax.management.monitor.StringMonitorMBean value = new javax.management.monitor.StringMonitor();
            value.setNotifyDiffer(true);
        assertEquals(true, value.getNotifyDiffer());
    }

    @Test
    void caseArrayTypeToString45575() throws Exception {
        javax.management.openmbean.ArrayType value = new javax.management.openmbean.ArrayType(1,javax.management.openmbean.SimpleType.STRING);
        assertEquals("javax.management.openmbean.ArrayType(name=[Ljava.lang.String;,dimension=1,elementType=javax.management.openmbean.SimpleType(name=java.lang.String),primitiveArray=false)", value.toString());
    }

    @Test
    void caseOpenTypeIsValue45743() throws Exception {
        javax.management.openmbean.OpenType value = javax.management.openmbean.SimpleType.STRING;
        assertEquals(true, value.isValue("one"));
    }

    @Test
    void caseOpenTypeEquals45744() throws Exception {
        javax.management.openmbean.OpenType value = javax.management.openmbean.SimpleType.STRING;
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseOpenTypeToString45746() throws Exception {
        javax.management.openmbean.OpenType value = javax.management.openmbean.SimpleType.STRING;
        assertEquals("javax.management.openmbean.SimpleType(name=java.lang.String)", value.toString());
    }

    @Test
    void caseSimpleTypeToString45765() throws Exception {
        javax.management.openmbean.SimpleType value = javax.management.openmbean.SimpleType.STRING;
        assertEquals("javax.management.openmbean.SimpleType(name=java.lang.String)", value.toString());
    }

    @Test
    void caseRoleToString46002() throws Exception {
        javax.management.relation.Role value = new javax.management.relation.Role("sample",List.of());
        assertEquals("role name: sample; role value: ", value.toString());
    }

    @Test
    void caseRoleInfoToString46020() throws Exception {
        javax.management.relation.RoleInfo value = new javax.management.relation.RoleInfo("sample","java.lang.String");
        assertEquals("role info name: sample; isReadable: true; isWritable: true; description: null; minimum degree: 1; maximum degree: 1; MBean class: java.lang.String", value.toString());
    }

    @Test
    void caseRoleListAddAll46033() throws Exception {
        javax.management.relation.RoleList value = new javax.management.relation.RoleList();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.addAll(1, new javax.management.relation.RoleList()));
    }

    @Test
    void caseRoleListAddAll46036() throws Exception {
        javax.management.relation.RoleList value = new javax.management.relation.RoleList();
        assertEquals(false, value.addAll(java.util.List.of()));
    }

    @Test
    void caseRoleListAddAll46037() throws Exception {
        javax.management.relation.RoleList value = new javax.management.relation.RoleList();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.addAll(1, java.util.List.of()));
    }

    @Test
    void caseRoleListSet46038() throws Exception {
        javax.management.relation.RoleList value = new javax.management.relation.RoleList();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.set(1, "one"));
    }

    @Test
    void caseRoleUnresolvedToString46067() throws Exception {
        javax.management.relation.RoleUnresolved value = new javax.management.relation.RoleUnresolved("sample",List.of(),1);
        assertEquals("role name: sample; value: ; problem type: 1", value.toString());
    }

    @Test
    void caseRoleUnresolvedListAddAll46076() throws Exception {
        javax.management.relation.RoleUnresolvedList value = new javax.management.relation.RoleUnresolvedList();
        assertEquals(false, value.addAll(new javax.management.relation.RoleUnresolvedList()));
    }

    @Test
    void caseRoleUnresolvedListAddAll46080() throws Exception {
        javax.management.relation.RoleUnresolvedList value = new javax.management.relation.RoleUnresolvedList();
        assertEquals(false, value.addAll(java.util.List.of()));
    }

    @Test
    void caseRoleUnresolvedListAddAll46081() throws Exception {
        javax.management.relation.RoleUnresolvedList value = new javax.management.relation.RoleUnresolvedList();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.addAll(1, java.util.List.of()));
    }

    @Test
    void caseRoleUnresolvedListSet46082() throws Exception {
        javax.management.relation.RoleUnresolvedList value = new javax.management.relation.RoleUnresolvedList();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.set(1, "one"));
    }
}
