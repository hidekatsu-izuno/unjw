//! In-process JMX notification values and listener delivery.

mod broadcast;
mod filter;
mod value;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{ABSTRACT, PROTECTED, PUBLIC, VARARGS},
    wasm::bytecode::{
        documents::{cast, field},
        exceptions::PAYLOAD,
        link::Linker,
    },
};

use super::{Class, Class::*, builtin};

const OBJECT: &str = "()Ljava/lang/Object;";
const STRING: &str = "()Ljava/lang/String;";
const INFO_ARRAY: &str = "[Ljavax/management/MBeanNotificationInfo;";
const GET_INFO: &str = "()[Ljavax/management/MBeanNotificationInfo;";
const INIT_INFO: &str = "([Ljavax/management/MBeanNotificationInfo;)V";
const INIT_EXEC_INFO: &str =
    "(Ljava/util/concurrent/Executor;[Ljavax/management/MBeanNotificationInfo;)V";
const INIT_EXEC: &str = "(Ljava/util/concurrent/Executor;)V";
pub(super) const ENTRY: &str = "(Ljavax/management/NotificationListener;Ljavax/management/NotificationFilter;Ljava/lang/Object;)V";
pub(super) const LISTENER: &str = "(Ljavax/management/NotificationListener;)V";
const SEND: &str = "(Ljavax/management/Notification;)V";
const HANDLE: &str =
    "(Ljavax/management/NotificationListener;Ljavax/management/Notification;Ljava/lang/Object;)V";
pub(super) const CALLBACK: &str = "(Ljavax/management/Notification;Ljava/lang/Object;)V";
const FILTER: &str = "(Ljavax/management/Notification;)Z";
pub(super) const SERVER_INIT: &str =
    "(Ljava/lang/String;Ljava/lang/Object;JLjavax/management/ObjectName;)V";
const INIT: &str = "(Ljava/lang/String;Ljava/lang/Object;J)V";
const INIT_TEXT: &str = "(Ljava/lang/String;Ljava/lang/Object;JLjava/lang/String;)V";
const INIT_TIME: &str = "(Ljava/lang/String;Ljava/lang/Object;JJ)V";
const INIT_FULL: &str = "(Ljava/lang/String;Ljava/lang/Object;JJLjava/lang/String;)V";
pub(super) const INFO: &str = "([Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
pub(in crate::wasm::bytecode) const SOURCE: u32 = 0;
pub(in crate::wasm::bytecode) const TYPE: u32 = 1;
pub(in crate::wasm::bytecode) const SEQUENCE: u32 = 2;
pub(in crate::wasm::bytecode) const TIME: u32 = 3;
pub(in crate::wasm::bytecode) const USER_DATA: u32 = 4;
pub(in crate::wasm::bytecode) const MESSAGE: u32 = 5;
pub(in crate::wasm::bytecode) const SERIAL_SOURCE: u32 = 6;
const TYPES: u32 = 3;

pub(super) const VALUE_FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I64,
    ValType::I64,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];
pub(super) const SUPPORT_FIELDS: &[ValType] = &[PAYLOAD; 3];
pub(super) const ENTRY_FIELDS: &[ValType] = &[PAYLOAD; 3];
pub(super) const MATCH_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32];
pub(super) const JOB_FIELDS: &[ValType] = &[PAYLOAD; 3];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Filter(filter::Op),
    ValueInit { time: bool, text: bool },
    SetSource,
    Get(u32),
    Set(u32),
    ValueText,
    ChangeInit,
    ServerInit,
    ServerText,
    InfoInit,
    Types,
    InfoClone,
    SupportInit { executor: bool, info: bool },
    SupportInfo,
    Add,
    Remove(bool),
    Match,
    Send,
    Handle,
    Deliver,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (ChangeNotification,"<init>","(Ljava/lang/Object;JJLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V")=>Self::ChangeInit,
        (ChangeNotification,"getAttributeName",STRING)=>Self::Get(7),
        (ChangeNotification,"getAttributeType",STRING)=>Self::Get(8),
        (ChangeNotification,"getOldValue",OBJECT)=>Self::Get(9),
        (ChangeNotification,"getNewValue",OBJECT)=>Self::Get(10),
        (ChangeFilter,"<init>","()V")=>Self::Filter(filter::Op::New(false)),
        (ChangeFilter,"enableAttribute"|"disableAttribute","(Ljava/lang/String;)V")=>Self::Filter(filter::Op::Attribute(name=="enableAttribute")),
        (ChangeFilter,"disableAllAttributes","()V")=>Self::Filter(filter::Op::Clear),
        (ChangeFilter,"getEnabledAttributes","()Ljava/util/Vector;")=>Self::Filter(filter::Op::Types),
        (ChangeFilter,"isNotificationEnabled",FILTER)=>Self::Filter(filter::Op::Change),
        (ServerNotification,"<init>",SERVER_INIT)=>Self::ServerInit,
        (ServerNotification,"getMBeanName","()Ljavax/management/ObjectName;")=>Self::Get(7),
        (ServerNotification,"toString",STRING)=>Self::ServerText,
        (Notification, "<init>", INIT | INIT_TEXT | INIT_TIME | INIT_FULL) => Self::ValueInit {
            time: matches!(descriptor, INIT_TIME | INIT_FULL), text: matches!(descriptor, INIT_TEXT | INIT_FULL)
        },
        (Notification, "getType", STRING) => Self::Get(TYPE),
        (Notification, "getMessage", STRING) => Self::Get(MESSAGE),
        (Notification, "getSequenceNumber", "()J") => Self::Get(SEQUENCE),
        (Notification, "getTimeStamp", "()J") => Self::Get(TIME),
        (Notification, "getUserData", OBJECT) => Self::Get(USER_DATA),
        (Notification, "setSequenceNumber", "(J)V") => Self::Set(SEQUENCE),
        (Notification, "setTimeStamp", "(J)V") => Self::Set(TIME),
        (Notification, "setUserData", "(Ljava/lang/Object;)V") => Self::Set(USER_DATA),
        (Notification, "setSource", "(Ljava/lang/Object;)V") => Self::SetSource,
        (Notification, "toString", STRING) => Self::ValueText,
        (NotificationInfo, "<init>", INFO) => Self::InfoInit,
        (NotificationInfo, "getNotifTypes", "()[Ljava/lang/String;") => Self::Types,
        (NotificationInfo, "clone", OBJECT) => Self::InfoClone,
        (NotificationBroadcaster, "addNotificationListener", ENTRY) => Self::Abstract,
        (NotificationBroadcaster, "removeNotificationListener", LISTENER) => Self::Abstract,
        (NotificationEmitter, "removeNotificationListener", ENTRY) => Self::Abstract,
        (NotificationBroadcaster, "getNotificationInfo", GET_INFO) => Self::Abstract,
        (NotificationListener, "handleNotification", CALLBACK) => Self::Abstract,
        (ReferenceFilter,"isNotificationEnabled",FILTER)=>Self::Filter(filter::Op::Reference),
        (FilterSupport|ServerFilter,"<init>","()V")=>Self::Filter(filter::Op::New(class==ServerFilter)),
        (FilterSupport,"enableType"|"disableType","(Ljava/lang/String;)V")=>Self::Filter(filter::Op::Type(name=="enableType")),
        (FilterSupport,"disableAllTypes","()V")=>Self::Filter(filter::Op::Clear),
        (FilterSupport,"getEnabledTypes","()Ljava/util/Vector;")=>Self::Filter(filter::Op::Types),
        (FilterSupport|ServerFilter,"isNotificationEnabled",FILTER)=>Self::Filter(filter::Op::Accept(class==ServerFilter)),
        (ServerFilter,"enableAllObjectNames"|"disableAllObjectNames","()V")=>Self::Filter(filter::Op::All(name=="enableAllObjectNames")),
        (ServerFilter,"enableObjectName"|"disableObjectName","(Ljavax/management/ObjectName;)V")=>Self::Filter(filter::Op::Name(name=="enableObjectName")),
        (ServerFilter,"getEnabledObjectNames"|"getDisabledObjectNames","()Ljava/util/Vector;")=>Self::Filter(filter::Op::Names(name=="getDisabledObjectNames")),
        (NotificationFilter, "isNotificationEnabled", FILTER) => Self::Abstract,
        (NotificationSupport, "<init>", "()V" | INIT_INFO | INIT_EXEC | INIT_EXEC_INFO) => Self::SupportInit {
            executor: matches!(descriptor, INIT_EXEC | INIT_EXEC_INFO), info: matches!(descriptor, INIT_INFO | INIT_EXEC_INFO)
        },
        (NotificationSupport, "getNotificationInfo", GET_INFO) => Self::SupportInfo,
        (NotificationSupport, "addNotificationListener", ENTRY) => Self::Add,
        (NotificationSupport, "removeNotificationListener", ENTRY | LISTENER) => Self::Remove(descriptor == ENTRY),
        (NotificationMatch, "test", "(Ljava/lang/Object;)Z") => Self::Match,
        (NotificationSupport, "sendNotification", SEND) => Self::Send,
        (NotificationSupport, "handleNotification", HANDLE) => Self::Handle,
        (NotificationJob, "run", "()V") => Self::Deliver,
    }

    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Filter(filter::Op::New(_) | filter::Op::Reference) => PUBLIC,
            Self::Filter(_) => PUBLIC | crate::java::classfile::SYNCHRONIZED,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::Handle => PROTECTED,
            Self::SupportInit { info: true, .. } => PUBLIC | VARARGS,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Filter(op) => return op.emit(class, linker, code),
            Self::Abstract => code.push(W::Unreachable),
            Self::ValueInit { time, text } => value::initialize(class, time, text, linker, code)?,
            Self::Get(slot) => field(class, slot, 0, code),
            Self::Set(slot) => set(0, class, slot, W::LocalGet(1), code),
            Self::SetSource => {
                set(0, class, SOURCE, W::LocalGet(1), code);
                set(0, class, SERIAL_SOURCE, W::LocalGet(1), code);
            }
            Self::ChangeInit => {
                use crate::wasm::bytecode::{collections, concat::word};
                let (_, init) =
                    collections::constructor(class, builtin(Notification), INIT_FULL, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::Call(word("jmx.attribute.change", linker)),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::Call(init),
                ]);
                for i in 0..4 {
                    set(0, class, 7 + i, W::LocalGet(5 + i), code);
                }
            }
            Self::ServerInit => {
                value::initialize(class, false, false, linker, code)?;
                set(0, class, 7, W::LocalGet(4), code);
            }
            Self::ServerText => value::server_text(class, linker, code)?,
            Self::ValueText => return value::text(class, linker, code),
            Self::InfoInit => return value::info(class, linker, code),
            Self::Types => return copied_array(class, TYPES, "[Ljava/lang/String;", linker, code),
            Self::InfoClone => code.extend([W::LocalGet(0), W::Call(linker.object_clone())]),
            other => return broadcast::emit(other, class, linker, code),
        }
        Ok(Vec::new())
    }
}

fn set(receiver: u32, class: u32, slot: u32, value: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(receiver),
        cast(class),
        value,
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
    ]);
}

fn array_or_empty<R: Read + Seek>(
    argument: u32,
    ty: u32,
    shared_empty: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(argument), W::RefIsNull]);
    if shared_empty {
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
            W::LocalGet(argument),
            cast(ty),
            W::ArrayLen,
            W::I32Eqz,
            W::End,
        ]);
    }
    code.push(W::If(BlockType::Result(PAYLOAD)));
    let empty = if shared_empty {
        super::EmptyArray::Types
    } else {
        super::EmptyArray::Notifications
    };
    empty.emit(ty, linker, code);
    code.extend([
        W::Else,
        W::LocalGet(argument),
        W::Call(linker.object_clone()),
        W::End,
    ]);
}

pub(super) fn copied_array<R: Read + Seek>(
    class: u32,
    slot: u32,
    descriptor: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let ty = linker.classes.load(descriptor)?;
    field(class, slot, 0, code);
    code.extend([
        W::LocalTee(1),
        cast(ty),
        W::ArrayLen,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Call(linker.object_clone()),
        W::Else,
        W::LocalGet(1),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}

pub(in crate::wasm::bytecode) fn checked_exceptions(
    owner: &str,
    name: &str,
    descriptor: &str,
) -> Option<&'static [&'static str]> {
    matches!(
        (owner, name, descriptor),
        (
            "javax/management/NotificationBroadcaster"
                | "javax/management/NotificationBroadcasterSupport"
                | "javax/management/NotificationEmitter",
            "removeNotificationListener",
            ENTRY | LISTENER
        )
    )
    .then_some(&["javax/management/ListenerNotFoundException"])
}
