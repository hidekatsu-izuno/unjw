//! Contracts for the WasmGC adapter. Guest object streams supply the Java
//! object values. Primitive and string replies are encoded by the server.
use super::Action::{self, *};

pub const CLASSES: &[&str] = &[
    "javax/management/ObjectName",
    "[Ljava/lang/String;",
    "java/rmi/MarshalledObject",
    "[Ljava/rmi/server/ObjID;",
    "java/rmi/server/ObjID",
    "java/rmi/server/UID",
    "java/rmi/dgc/VMID",
    "java/rmi/dgc/Lease",
    "[B",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Argument {
    None,
    Name,
    Text,
    Names,
    EmptyQuery,
}
pub struct BeanMethod {
    pub action: Action,
    pub name: &'static str,
    pub descriptor: &'static str,
    pub arguments: Argument,
}
pub fn bean_methods() -> impl Iterator<Item = BeanMethod> {
    use Argument::*;
    [
        (Domain, "getDefaultDomain", "()Ljava/lang/String;", None),
        (Domains, "getDomains", "()[Ljava/lang/String;", None),
        (Count, "getMBeanCount", "()Ljava/lang/Integer;", None),
        (
            Attribute,
            "getAttribute",
            "(Ljavax/management/ObjectName;Ljava/lang/String;)Ljava/lang/Object;",
            Text,
        ),
        (
            Attributes,
            "getAttributes",
            "(Ljavax/management/ObjectName;[Ljava/lang/String;)Ljavax/management/AttributeList;",
            Names,
        ),
        (
            Registered,
            "isRegistered",
            "(Ljavax/management/ObjectName;)Z",
            Name,
        ),
        (
            Info,
            "getMBeanInfo",
            "(Ljavax/management/ObjectName;)Ljavax/management/MBeanInfo;",
            Name,
        ),
        (
            Instance,
            "getObjectInstance",
            "(Ljavax/management/ObjectName;)Ljavax/management/ObjectInstance;",
            Name,
        ),
        (
            InstanceOf,
            "isInstanceOf",
            "(Ljavax/management/ObjectName;Ljava/lang/String;)Z",
            Text,
        ),
        (
            QueryNames,
            "queryNames",
            "(Ljavax/management/ObjectName;Ljavax/management/QueryExp;)Ljava/util/Set;",
            EmptyQuery,
        ),
        (
            QueryBeans,
            "queryMBeans",
            "(Ljavax/management/ObjectName;Ljavax/management/QueryExp;)Ljava/util/Set;",
            EmptyQuery,
        ),
    ]
    .into_iter()
    .map(|(action, name, descriptor, arguments)| BeanMethod {
        action,
        name,
        descriptor,
        arguments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exposed_bean_calls() {
        let mut actions = std::collections::BTreeSet::new();
        for m in bean_methods() {
            assert!(actions.insert(m.action as i64));
            let params = m.descriptor.split_once(')').unwrap().0;
            assert_eq!(
                params.matches(';').count(),
                match m.arguments {
                    Argument::None => 0,
                    Argument::Name => 1,
                    _ => 2,
                }
            );
            assert_eq!(
                m.descriptor.ends_with(")Z"),
                matches!(m.action, Registered | InstanceOf)
            );
        }
        assert_eq!(
            actions.into_iter().collect::<Vec<_>>(),
            (Domain as i64..=QueryBeans as i64).collect::<Vec<_>>()
        );
    }
}
