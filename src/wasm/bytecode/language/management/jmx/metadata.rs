//! Persistent fields of MBean metadata, relations and notification filters.
use super::monitor::Class::MonitorNotification;
use super::relation::Class as Rel;
use super::{Class, Class::*, builtin};
use crate::wasm::bytecode::{
    exceptions::Builtin,
    resource::serialization::platform::{Descriptor, Fields},
};

pub(in crate::wasm::bytecode) const CUSTOM: [(Builtin, u32); 2] =
    [(builtin(Feature), 2), (builtin(Info), 6)];
pub(in crate::wasm::bytecode) const DESCRIPTOR_INTERFACE: Builtin = builtin(Class::Descriptor);
pub(in crate::wasm::bytecode) const SERVICE_URL: Builtin = builtin(ServiceUrl);
pub(in crate::wasm::bytecode) const PRINCIPAL: Builtin = builtin(JmxPrincipal);
pub(in crate::wasm::bytecode) const REMOTE_NOTIFICATIONS: [Builtin; 2] =
    [builtin(TargetedNotification), builtin(NotificationResult)];

pub(in crate::wasm::bytecode) fn descriptor(k: Class) -> Option<Descriptor> {
    let (uid, fields): (i64, Fields) = match k {
        // The endpoint is serialized by the inherited RemoteObject slot.
        Wire(super::wire::Class::ServerStub | super::wire::Class::ConnectionStub) => (2, &[]),
        Instance => (
            -4099952623687795850,
            &[
                ("className", "Ljava/lang/String;"),
                ("name", "Ljavax/management/ObjectName;"),
            ],
        ),
        ServiceUrl => (
            8173364409860779292,
            &[
                ("port", "I"),
                ("host", "Ljava/lang/String;"),
                ("protocol", "Ljava/lang/String;"),
                ("urlPath", "Ljava/lang/String;"),
            ],
        ),
        JmxPrincipal => (-4184480100214577411, &[("name", "Ljava/lang/String;")]),
        QueryEval => (2675899265640874796, &[]),
        RelationalExp => (
            -5690656271650491000,
            &[
                ("relOp", "I"),
                ("exp1", "Ljavax/management/ValueExp;"),
                ("exp2", "Ljavax/management/ValueExp;"),
            ],
        ),
        QualifiedExp => (8832517277410933254, &[("className", "Ljava/lang/String;")]),
        ClassExp => (-1081892073854801359, &[("attr", "Ljava/lang/String;")]),
        AttributeExp => (-7768025046539163385, &[("attr", "Ljava/lang/String;")]),
        ScalarExp => (-4679739485102359104, &[("val", "Ljava/lang/Number;")]),
        StringExp => (-3256390509806284044, &[("val", "Ljava/lang/String;")]),
        AttributeList => (-4077085769279709076, &[]),
        // Role lists inherit ArrayList's stream data. Their typeSafe and
        // tainted flags are transient, including after asList() was called.
        Relation(Rel::RoleList) => (5568344346499649313, &[]),
        Relation(Rel::RoleUnresolvedList) => (4054902803091433324, &[]),
        Relation(Rel::Role) => (
            -279985518429862552,
            &[
                ("name", "Ljava/lang/String;"),
                ("objectNameList", "Ljava/util/List;"),
            ],
        ),
        Relation(Rel::RoleUnresolved) => (
            -48350262537070138,
            &[
                ("problemType", "I"),
                ("roleName", "Ljava/lang/String;"),
                ("roleValue", "Ljava/util/List;"),
            ],
        ),
        Relation(Rel::RoleResult) => (
            -6304063118040985512,
            &[
                ("roleList", "Ljavax/management/relation/RoleList;"),
                (
                    "unresolvedRoleList",
                    "Ljavax/management/relation/RoleUnresolvedList;",
                ),
            ],
        ),
        Relation(Rel::RoleInfo) => (
            2504952983494636987,
            &[
                ("isReadable", "Z"),
                ("isWritable", "Z"),
                ("maxDegree", "I"),
                ("minDegree", "I"),
                ("description", "Ljava/lang/String;"),
                ("name", "Ljava/lang/String;"),
                ("referencedMBeanClassName", "Ljava/lang/String;"),
            ],
        ),
        Relation(Rel::RelationTypeSupport) => (
            4611072955724144607,
            &[
                ("isInRelationService", "Z"),
                ("roleName2InfoMap", "Ljava/util/Map;"),
                ("typeName", "Ljava/lang/String;"),
            ],
        ),
        ChangeNotification => (
            535176054565814134,
            &[
                ("attributeName", "Ljava/lang/String;"),
                ("attributeType", "Ljava/lang/String;"),
                ("newValue", "Ljava/lang/Object;"),
                ("oldValue", "Ljava/lang/Object;"),
            ],
        ),
        ServerNotification => (
            2876477500475969677,
            &[("objectName", "Ljavax/management/ObjectName;")],
        ),
        TimerNotification => (
            1798492029603825750,
            &[("notificationID", "Ljava/lang/Integer;")],
        ),
        Monitor(MonitorNotification) => (
            -4608189663661929204,
            &[
                ("derivedGauge", "Ljava/lang/Object;"),
                ("observedAttribute", "Ljava/lang/String;"),
                ("observedObject", "Ljavax/management/ObjectName;"),
                ("trigger", "Ljava/lang/Object;"),
            ],
        ),
        ConnectionNotification => (
            -2331308725952627538,
            &[("connectionId", "Ljava/lang/String;")],
        ),
        TargetedNotification => (
            7676132089779300926,
            &[
                ("id", "Ljava/lang/Integer;"),
                ("notif", "Ljavax/management/Notification;"),
            ],
        ),
        NotificationResult => (
            1191800228721395279,
            &[
                ("earliestSequenceNumber", "J"),
                ("nextSequenceNumber", "J"),
                (
                    "targetedNotifications",
                    "[Ljavax/management/remote/TargetedNotification;",
                ),
            ],
        ),
        FilterSupport => (6579080007561786969, &[("enabledTypes", "Ljava/util/List;")]),
        ServerFilter => (
            2605900539589789736,
            &[
                ("deselectedNames", "Ljava/util/List;"),
                ("selectedNames", "Ljava/util/List;"),
            ],
        ),
        ChangeFilter => (
            -6347317584796410029,
            &[("enabledAttributes", "Ljava/util/Vector;")],
        ),
        Feature => (
            3952882688968447265,
            &[
                ("description", "Ljava/lang/String;"),
                ("name", "Ljava/lang/String;"),
            ],
        ),
        Info => (
            -6451021435135161911,
            &[
                ("attributes", "[Ljavax/management/MBeanAttributeInfo;"),
                ("className", "Ljava/lang/String;"),
                ("constructors", "[Ljavax/management/MBeanConstructorInfo;"),
                ("description", "Ljava/lang/String;"),
                ("notifications", "[Ljavax/management/MBeanNotificationInfo;"),
                ("operations", "[Ljavax/management/MBeanOperationInfo;"),
            ],
        ),
        AttributeInfo => (
            8644704819898565848,
            &[
                ("is", "Z"),
                ("isRead", "Z"),
                ("isWrite", "Z"),
                ("attributeType", "Ljava/lang/String;"),
            ],
        ),
        ParameterInfo => (7432616882776782338, &[("type", "Ljava/lang/String;")]),
        OperationInfo => (
            -6178860474881375330,
            &[
                ("impact", "I"),
                ("signature", "[Ljavax/management/MBeanParameterInfo;"),
                ("type", "Ljava/lang/String;"),
            ],
        ),
        ConstructorInfo => (
            4433990064191844427,
            &[("signature", "[Ljavax/management/MBeanParameterInfo;")],
        ),
        NotificationInfo => (-3888371564530107064, &[("types", "[Ljava/lang/String;")]),
        _ => return None,
    };
    Some(Descriptor {
        uid,
        fields,
        custom: matches!(
            k,
            Feature
                | ScalarExp
                | Info
                | ServerFilter
                | Relation(
                    Rel::Role
                        | Rel::RoleUnresolved
                        | Rel::RoleInfo
                        | Rel::RoleResult
                        | Rel::RelationTypeSupport
                )
        ),
    })
}

pub(in crate::wasm::bytecode) fn slot(k: Class, name: &str) -> Option<u32> {
    Some(match (k, name) {
        (RelationalExp, "relOp") | (AttributeExp | ClassExp, "attr") | (ScalarExp | StringExp, "val") => 0,
        (QualifiedExp, "className") | (RelationalExp, "exp1") => 1,
        (RelationalExp, "exp2") => 2,
        (ServiceUrl, "protocol") => 0,
        (ServiceUrl, "host") => 1,
        (ServiceUrl, "urlPath") => 2,
        (ServiceUrl, "port") => 4,
        (Instance | JmxPrincipal, "name") => 0,
        (Instance, "className") => 1,
        (Relation(Rel::Role | Rel::RoleInfo), "name")
        | (Relation(Rel::RoleUnresolved), "roleName")
        | (Relation(Rel::RoleResult), "roleList")
        | (Relation(Rel::RelationTypeSupport), "typeName") => 0,
        (Relation(Rel::Role), "objectNameList")
        | (Relation(Rel::RoleUnresolved), "roleValue")
        | (Relation(Rel::RoleResult), "unresolvedRoleList")
        | (Relation(Rel::RoleInfo), "referencedMBeanClassName")
        | (Relation(Rel::RelationTypeSupport), "roleName2InfoMap") => 1,
        (Relation(Rel::RoleUnresolved), "problemType")
        | (Relation(Rel::RoleInfo), "isReadable")
        | (Relation(Rel::RelationTypeSupport), "isInRelationService") => 2,
        (Relation(Rel::RoleInfo), "isWritable") => 3,
        (Relation(Rel::RoleInfo), "minDegree") => 4,
        (Relation(Rel::RoleInfo), "maxDegree") => 5,
        (Relation(Rel::RoleInfo), "description") => 6,
        (ChangeNotification, "attributeName")
        | (ServerNotification, "objectName")
        | (TimerNotification, "notificationID")
        | (Monitor(MonitorNotification), "observedObject")
        | (ConnectionNotification, "connectionId") => 7,
        (ChangeNotification, "attributeType")
        | (Monitor(MonitorNotification), "observedAttribute") => 8,
        (ChangeNotification, "oldValue") | (Monitor(MonitorNotification), "derivedGauge") => 9,
        (ChangeNotification, "newValue") | (Monitor(MonitorNotification), "trigger") => 10,
        (TargetedNotification, "notif") | (NotificationResult, "earliestSequenceNumber") => 0,
        (TargetedNotification, "id") | (NotificationResult, "nextSequenceNumber") => 1,
        (NotificationResult, "targetedNotifications") => 2,
        (FilterSupport, "enabledTypes") | (ChangeFilter, "enabledAttributes") => 0,
        (ServerFilter, "selectedNames") => 1,
        (ServerFilter, "deselectedNames") => 2,
        (Feature, "name") | (Info, "className") => 0,
        (Feature | Info, "description") => 1,
        (Info, "attributes") => 2,
        (Info, "constructors") => 3,
        (Info, "operations") => 4,
        (Info, "notifications") => 5,
        (AttributeInfo, "attributeType")
        | (ParameterInfo, "type")
        | (OperationInfo | ConstructorInfo, "signature")
        | (NotificationInfo, "types") => 3,
        (AttributeInfo, "isRead") | (OperationInfo, "type") => 4,
        (AttributeInfo, "isWrite") | (OperationInfo, "impact") => 5,
        (AttributeInfo, "is") => 6,
        _ => return None,
    })
}
