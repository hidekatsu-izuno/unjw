//! Declaration annotation lookups use class identities, including across loaders.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{ANNOTATION, AnnotationMetadata, AnnotationValue, RuntimeAnnotation},
    wasm::{
        archive_runtime::Import,
        dynamic_class::{
            ANNOTATION_DECLARED, ANNOTATION_INHERITED, ANNOTATION_MALFORMED, ANNOTATION_RUNTIME,
            CLASS_ID_BASE,
        },
    },
};

use super::Class;
use crate::wasm::bytecode::{
    Body, Signature, Value,
    classes::Classes,
    documents::{field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{Linker, NULL_REF},
    reflection::CLASS_ID,
    resource::{
        class_type::FLAGS,
        lookup::{DEFINING_LOADER, NAME, SUPERCLASS, load_named},
    },
    standard,
};

const SUBJECT: u32 = 0;
const QUERY: u32 = 1;

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    mirror: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const POLICY: u32 = 2;
    const DECLARATION: u32 = 3;
    let info = linker.annotation_metadata();
    let malformed = linker.exception(Builtin::Annotation(Class::FormatError));
    nonnull(QUERY, linker, code);
    let get_annotation = virtual_call(
        Builtin::Class,
        "getAnnotation",
        "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
        linker,
    )?;
    field(mirror, CLASS_ID, SUBJECT, code);
    code.extend([W::I32Const(CLASS_ID_BASE), W::I32GeS]);
    field(mirror, CLASS_ID, SUBJECT, code);
    code.extend([
        W::I32Const(i32::MAX),
        W::I32Ne,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(SUBJECT),
        W::LocalGet(QUERY),
        W::Call(get_annotation),
        W::RefIsNull,
        W::I32Eqz,
        W::Return,
        W::End,
    ]);
    field(mirror, FLAGS, QUERY, code);
    code.extend([
        W::I32Const(i32::from(ANNOTATION)),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(QUERY),
        W::RefNull(NULL_REF),
        W::Call(info),
        W::LocalTee(POLICY),
    ]);
    check_malformed(malformed, code);
    code.extend([
        W::LocalGet(POLICY),
        W::I32Const(ANNOTATION_RUNTIME),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(SUBJECT),
        W::LocalGet(QUERY),
        W::Call(info),
        W::LocalTee(DECLARATION),
    ]);
    check_malformed(malformed, code);
    code.extend([
        W::LocalGet(DECLARATION),
        W::I32Const(ANNOTATION_DECLARED),
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(POLICY),
        W::I32Const(ANNOTATION_INHERITED),
        W::I32And,
        W::I32Eqz,
        W::BrIf(1),
    ]);
    field(mirror, SUPERCLASS, SUBJECT, code);
    code.extend([
        W::LocalTee(SUBJECT),
        W::RefIsNull,
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![ValType::I32; 2])
}

fn check_malformed(exception: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::I32Const(0), W::I32LtS, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(exception));
    code.push(W::End);
}

pub(in crate::wasm::bytecode) fn signature(mirror: u32) -> Signature {
    Signature {
        params: vec![Value::Ref(mirror); 2],
        result: Some(Value::Int),
    }
}

struct Row {
    class: u32,
    flags: i32,
    annotations: Vec<u32>,
}

pub(in crate::wasm::bytecode) fn metadata<R: Read + Seek>(
    classes: &Classes<R>,
    dynamic: Option<u32>,
) -> Body {
    let mirror = classes.loaded(Builtin::Class.name()).expect("Class mirror");
    let mut rows = Vec::new();
    for class in 0..classes.count() {
        let metadata = if let Some(file) = classes.file(class) {
            match file.runtime_annotations(|_| true) {
                Ok(annotations) => Some(AnnotationMetadata::read(annotations)),
                Err(_) => {
                    rows.push(Row {
                        class,
                        flags: ANNOTATION_MALFORMED,
                        annotations: Vec::new(),
                    });
                    continue;
                }
            }
        } else if let Some(builtin) = classes.builtin(class) {
            builtin_annotations(builtin, classes.target_release()).map(AnnotationMetadata::read)
        } else {
            None
        };
        let Some(metadata) = metadata else {
            continue;
        };
        let flags = (i32::from(metadata.runtime) * ANNOTATION_RUNTIME)
            | (i32::from(metadata.inherited) * ANNOTATION_INHERITED);
        let mut annotations: Vec<_> = metadata
            .names
            .iter()
            .filter_map(|name| classes.loaded(name))
            .filter(|&annotation| classes.access(annotation) & ANNOTATION != 0)
            .collect();
        annotations.sort_unstable();
        annotations.dedup();
        if flags != 0 || !annotations.is_empty() {
            rows.push(Row {
                class,
                flags,
                annotations,
            });
        }
    }
    rows.sort_unstable_by_key(|row| row.class);

    const ACTUAL: u32 = 2;
    const TARGET: u32 = 3;
    let mut code = Vec::new();
    field(mirror, CLASS_ID, SUBJECT, &mut code);
    code.push(W::LocalSet(ACTUAL));
    if let Some(dynamic) = dynamic {
        code.extend([
            W::LocalGet(ACTUAL),
            W::I32Const(CLASS_ID_BASE),
            W::I32GeS,
            W::If(BlockType::Empty),
            W::LocalGet(SUBJECT),
            W::LocalGet(QUERY),
            W::Call(dynamic),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(QUERY),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
    ]);
    field(mirror, CLASS_ID, QUERY, &mut code);
    code.extend([W::End, W::LocalSet(TARGET)]);
    dispatch(&rows, ACTUAL, TARGET, &mut code);
    code.push(W::End);
    Body::new([ValType::I32; 2], code)
}

fn dispatch(rows: &[Row], actual: u32, target: u32, code: &mut Vec<W<'static>>) {
    match rows {
        [] => code.push(W::I32Const(0)),
        [row] => {
            code.extend([
                W::LocalGet(actual),
                W::I32Const(row.class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            for &annotation in &row.annotations {
                code.extend([
                    W::LocalGet(target),
                    W::I32Const(annotation as i32),
                    W::I32Eq,
                    W::If(BlockType::Empty),
                    W::I32Const(row.flags | ANNOTATION_DECLARED),
                    W::Return,
                    W::End,
                ]);
            }
            code.extend([W::I32Const(row.flags), W::Return, W::End, W::I32Const(0)]);
        }
        rows => {
            let (lower, upper) = rows.split_at(rows.len() / 2);
            code.extend([
                W::LocalGet(actual),
                W::I32Const(upper[0].class as i32),
                W::I32LtU,
                W::If(BlockType::Result(ValType::I32)),
            ]);
            dispatch(lower, actual, target, code);
            code.push(W::Else);
            dispatch(upper, actual, target, code);
            code.push(W::End);
        }
    }
}

pub(in crate::wasm::bytecode) fn builtin_annotations(
    builtin: Builtin,
    release: u16,
) -> Option<Vec<RuntimeAnnotation>> {
    if let Builtin::Annotation(kind) = builtin {
        return platform_annotations(kind, release);
    }
    // A single abstract method alone does not imply @FunctionalInterface.
    let name = builtin.name();
    if (name.starts_with("java/util/function/") && builtin.is_interface())
        || matches!(name, "java/lang/Runnable" | "java/util/concurrent/Callable" | "java/util/Comparator")
    {
        return Some(vec![RuntimeAnnotation {
            descriptor: "Ljava/lang/FunctionalInterface;".into(),
            elements: Default::default(),
        }]);
    }
    None
}

pub(super) fn platform_metadata(class: Class, release: u16) -> Option<AnnotationMetadata> {
    Some(AnnotationMetadata::read(platform_annotations(
        class, release,
    )?))
}

pub(in crate::wasm::bytecode) fn platform_annotations(
    class: Class,
    release: u16,
) -> Option<Vec<RuntimeAnnotation>> {
    use Class::*;
    let documented = RuntimeAnnotation {
        descriptor: "Ljava/lang/annotation/Documented;".into(),
        elements: Default::default(),
    };
    let retention = |policy: &str| RuntimeAnnotation {
        descriptor: "Ljava/lang/annotation/Retention;".into(),
        elements: [(
            "value".into(),
            AnnotationValue::Enum {
                descriptor: "Ljava/lang/annotation/RetentionPolicy;".into(),
                name: policy.into(),
            },
        )]
        .into(),
    };
    let target = |targets: &[&str]| RuntimeAnnotation {
        descriptor: "Ljava/lang/annotation/Target;".into(),
        elements: [(
            "value".into(),
            AnnotationValue::Array(
                targets
                    .iter()
                    .map(|&name| AnnotationValue::Enum {
                        descriptor: "Ljava/lang/annotation/ElementType;".into(),
                        name: name.into(),
                    })
                    .collect(),
            ),
        )]
        .into(),
    };
    let annotations = match class {
        Jakarta(class) if class.constants().is_none() => {
            use super::jakarta::Class::*;
            let runtime = retention("RUNTIME");
            match class {
                Validation(_, _) | Valid | ConvertGroup | ConvertGroupList => {
                    let targets = if matches!(class, Valid | ConvertGroup | ConvertGroupList) {
                        target(&["METHOD", "FIELD", "CONSTRUCTOR", "PARAMETER", "TYPE_USE"])
                    } else {
                        target(&[
                            "METHOD",
                            "FIELD",
                            "ANNOTATION_TYPE",
                            "CONSTRUCTOR",
                            "PARAMETER",
                            "TYPE_USE",
                        ])
                    };
                    let Some(container) = class.container() else {
                        return Some(vec![targets, runtime, documented]);
                    };
                    let repeatable = RuntimeAnnotation {
                        descriptor: "Ljava/lang/annotation/Repeatable;".into(),
                        elements: [(
                            "value".into(),
                            AnnotationValue::Class(format!("L{};", container.name())),
                        )]
                        .into(),
                    };
                    if class == ConvertGroup {
                        return Some(vec![targets, runtime, repeatable, documented]);
                    }
                    let constraint = RuntimeAnnotation {
                        descriptor: "Ljakarta/validation/Constraint;".into(),
                        elements: [("validatedBy".into(), AnnotationValue::Array(Vec::new()))]
                            .into(),
                    };
                    return Some(if class.validation_documented_first() {
                        vec![documented, constraint, targets, runtime, repeatable]
                    } else {
                        vec![targets, runtime, repeatable, documented, constraint]
                    });
                }
                NoSql(api) => return Some(vec![runtime, target(api.targets()?)]),
                ValidationApi(_) | ValidationPayload | ValidationDefault => return None,
                SupportedValidationTarget => {
                    return Some(vec![documented, target(&["TYPE"]), runtime]);
                }
                ValidateOnExecution => {
                    return Some(vec![
                        target(&["CONSTRUCTOR", "METHOD", "TYPE", "PACKAGE"]),
                        runtime,
                        documented,
                    ]);
                }
                ExtractedValue => return Some(vec![runtime, target(&["TYPE_USE"]), documented]),
                UnwrapByDefault => return Some(vec![target(&["TYPE"]), runtime, documented]),
                OverridesAttribute | OverridesAttributeList => {
                    let mut meta = vec![documented, runtime, target(&["METHOD"])];
                    if let Some(container) = class.container() {
                        meta.push(RuntimeAnnotation {
                            descriptor: "Ljava/lang/annotation/Repeatable;".into(),
                            elements: [(
                                "value".into(),
                                AnnotationValue::Class(format!("L{};", container.name())),
                            )]
                            .into(),
                        });
                    }
                    return Some(meta);
                }
                ValidationConstraint => {
                    return Some(vec![documented, target(&["ANNOTATION_TYPE"]), runtime]);
                }
                GroupSequence => return Some(vec![target(&["TYPE"]), runtime, documented]),
                ReportAsSingleViolation => {
                    return Some(vec![target(&["ANNOTATION_TYPE"]), runtime, documented]);
                }
                RestGet | RestHead | RestPost | RestPut | RestPatch | RestDelete | RestOptions => {
                    let verb = class.name().rsplit('/').next()?;
                    return Some(vec![
                        target(&["METHOD"]),
                        runtime,
                        RuntimeAnnotation {
                            descriptor: "Ljakarta/ws/rs/HttpMethod;".into(),
                            elements: [(
                                "value".into(),
                                AnnotationValue::String(verb.encode_utf16().collect()),
                            )]
                            .into(),
                        },
                        documented,
                    ]);
                }
                RestProduces | RestConsumes => {
                    return Some(vec![
                        RuntimeAnnotation {
                            descriptor: "Ljava/lang/annotation/Inherited;".into(),
                            elements: Default::default(),
                        },
                        target(&["TYPE", "METHOD"]),
                        runtime,
                        documented,
                    ]);
                }
                RestPath => {
                    return Some(vec![target(&["TYPE", "METHOD"]), runtime, documented]);
                }
                RestApplicationPath => return Some(vec![documented, target(&["TYPE"]), runtime]),
                RestConstrainedTo | RestProvider | RestPreMatching => {
                    return Some(vec![target(&["TYPE"]), runtime, documented]);
                }
                RestPathParam | RestQueryParam | RestMatrixParam | RestCookieParam
                | RestHeaderParam | RestFormParam | RestDefaultValue | RestBeanParam
                | RestContext => {
                    return Some(vec![
                        target(&["PARAMETER", "METHOD", "FIELD"]),
                        runtime,
                        documented,
                    ]);
                }
                RestEncoded => {
                    return Some(vec![
                        target(&["PARAMETER", "METHOD", "FIELD", "CONSTRUCTOR", "TYPE"]),
                        runtime,
                        documented,
                    ]);
                }
                RestHttpMethod | RestNameBinding => {
                    return Some(vec![target(&["ANNOTATION_TYPE"]), runtime, documented]);
                }
                RestLazy => return Some(vec![target(&["TYPE"]), runtime, documented]),
                RestSuspended => return Some(vec![target(&["PARAMETER"]), runtime, documented]),
                Provider => return None,
                OnOpen | OnClose | OnError | OnMessage => {
                    return Some(vec![runtime, target(&["METHOD"])]);
                }
                ClientEndpoint | ServerEndpoint => return Some(vec![runtime, target(&["TYPE"])]),
                PathParam => return Some(vec![runtime, target(&["PARAMETER"])]),
                XmlAccessorOrder | XmlAccessorType => {
                    return Some(vec![
                        RuntimeAnnotation {
                            descriptor: "Ljava/lang/annotation/Inherited;".into(),
                            elements: Default::default(),
                        },
                        runtime,
                        target(&["PACKAGE", "TYPE"]),
                    ]);
                }
                XmlRootElement | XmlRegistry | XmlEnum | XmlType => {
                    return Some(vec![runtime, target(&["TYPE"])]);
                }
                XmlSeeAlso => return Some(vec![target(&["TYPE"]), runtime]),
                XmlAttribute | XmlValue | XmlID | XmlIDREF | XmlElementWrapper | XmlAnyAttribute
                | XmlAnyElement | XmlElementRef | XmlElementRefs | XmlElements | XmlMixed => {
                    return Some(vec![runtime, target(&["FIELD", "METHOD"])]);
                }
                XmlTransient | XmlInlineBinaryData => {
                    return Some(vec![runtime, target(&["FIELD", "METHOD", "TYPE"])]);
                }
                XmlList | XmlMimeType | XmlElement | XmlAttachmentRef => {
                    return Some(vec![runtime, target(&["FIELD", "METHOD", "PARAMETER"])]);
                }
                XmlElementDecl => return Some(vec![runtime, target(&["METHOD"])]),
                XmlEnumValue => return Some(vec![runtime, target(&["FIELD"])]),
                XmlNs => return Some(vec![runtime, target(&[])]),
                XmlSchema | XmlSchemaTypes | XmlJavaTypeAdapters => {
                    return Some(vec![runtime, target(&["PACKAGE"])]);
                }
                XmlSchemaType => {
                    return Some(vec![runtime, target(&["FIELD", "METHOD", "PACKAGE"])]);
                }
                XmlJavaTypeAdapter => {
                    return Some(vec![
                        runtime,
                        target(&["PACKAGE", "FIELD", "METHOD", "TYPE", "PARAMETER"]),
                    ]);
                }
                TransactionScoped => {
                    return Some(vec![
                        runtime,
                        target(&["TYPE", "METHOD", "FIELD"]),
                        RuntimeAnnotation {
                            descriptor: format!("L{};", NormalScope.name()),
                            elements: [("passivating".into(), AnnotationValue::Boolean(true))]
                                .into(),
                        },
                    ]);
                }
                Transactional => {
                    let marker = |descriptor: &str| RuntimeAnnotation {
                        descriptor: descriptor.into(),
                        elements: Default::default(),
                    };
                    return Some(vec![
                        marker("Ljava/lang/annotation/Inherited;"),
                        marker("Ljakarta/interceptor/InterceptorBinding;"),
                        target(&["TYPE", "METHOD"]),
                        runtime,
                    ]);
                }
                Generated => {
                    return Some(vec![
                        documented,
                        retention("SOURCE"),
                        target(&[
                            "PACKAGE",
                            "TYPE",
                            "ANNOTATION_TYPE",
                            "METHOD",
                            "CONSTRUCTOR",
                            "FIELD",
                            "LOCAL_VARIABLE",
                            "PARAMETER",
                        ]),
                    ]);
                }
                Nonnull | Nullable => return Some(vec![documented, runtime]),
                PostConstruct | PreDestroy => {
                    return Some(vec![documented, runtime, target(&["METHOD"])]);
                }
                Priority => return Some(vec![runtime, documented]),
                Resource | DataSourceDefinition => {
                    let targets = if class == Resource {
                        target(&["TYPE", "FIELD", "METHOD"])
                    } else {
                        target(&["TYPE"])
                    };
                    let container = class.container()?.name();
                    return Some(vec![
                        targets,
                        runtime,
                        RuntimeAnnotation {
                            descriptor: "Ljava/lang/annotation/Repeatable;".into(),
                            elements: [(
                                "value".into(),
                                AnnotationValue::Class(format!("L{container};")),
                            )]
                            .into(),
                        },
                    ]);
                }
                DataSourceDefinitions => return Some(vec![target(&["TYPE"]), runtime]),
                Resources | DeclareRoles | RunAs => {
                    return Some(vec![documented, runtime, target(&["TYPE"])]);
                }
                RolesAllowed | DenyAll | PermitAll => {
                    return Some(vec![documented, runtime, target(&["TYPE", "METHOD"])]);
                }
                Inject => {
                    return Some(vec![
                        target(&["METHOD", "CONSTRUCTOR", "FIELD"]),
                        runtime,
                        documented,
                    ]);
                }
                Qualifier | Scope | NormalScope | InterceptorBinding => {
                    return Some(vec![target(&["ANNOTATION_TYPE"]), runtime, documented]);
                }
                Dependent | ApplicationScoped | RequestScoped | SessionScoped
                | ConversationScoped => {
                    let (targets, scope) = if class == Dependent {
                        (target(&["METHOD", "TYPE", "FIELD"]), Scope)
                    } else {
                        (target(&["TYPE", "METHOD", "FIELD"]), NormalScope)
                    };
                    return Some(vec![
                        targets,
                        runtime,
                        documented,
                        RuntimeAnnotation {
                            descriptor: format!("L{};", scope.name()),
                            elements: if matches!(class, SessionScoped | ConversationScoped) {
                                [("passivating".into(), AnnotationValue::Boolean(true))].into()
                            } else {
                                Default::default()
                            },
                        },
                        RuntimeAnnotation {
                            descriptor: "Ljava/lang/annotation/Inherited;".into(),
                            elements: Default::default(),
                        },
                    ]);
                }
                Nonbinding => return Some(vec![runtime, target(&["METHOD"])]),
                BceDiscovery | BceEnhancement | BceRegistration | BceSynthesis | BceValidation => {
                    return Some(vec![target(&["METHOD"]), runtime]);
                }
                BceSkipIfPortableExtensionPresent => return Some(vec![target(&["TYPE"]), runtime]),
                WithAnnotations => return Some(vec![runtime, target(&["PARAMETER"])]),
                Specializes => return Some(vec![target(&["TYPE", "METHOD"]), runtime, documented]),
                Model
                | Decorated
                | Intercepted
                | Initialized
                | BeforeDestroyed
                | Destroyed
                | ActivateRequestContext => {
                    let marker = |kind: super::jakarta::Class| RuntimeAnnotation {
                        descriptor: format!("L{};", kind.name()),
                        elements: Default::default(),
                    };
                    return Some(match class {
                        Model => vec![
                            marker(Named),
                            marker(RequestScoped),
                            documented,
                            marker(Stereotype),
                            target(&["TYPE", "METHOD", "FIELD"]),
                            runtime,
                        ],
                        Decorated | Intercepted => vec![
                            target(&["PARAMETER", "FIELD"]),
                            runtime,
                            documented,
                            marker(Qualifier),
                        ],
                        ActivateRequestContext => vec![
                            marker(InterceptorBinding),
                            target(&["METHOD", "TYPE"]),
                            runtime,
                            documented,
                        ],
                        _ => vec![
                            marker(Qualifier),
                            target(&["TYPE", "METHOD", "PARAMETER", "FIELD"]),
                            runtime,
                            documented,
                        ],
                    });
                }
                Observes | ObservesAsync | Disposes | TransientReference => {
                    return Some(vec![target(&["PARAMETER"]), runtime, documented]);
                }
                Produces => return Some(vec![target(&["METHOD", "FIELD"]), runtime, documented]),
                Alternative => {
                    return Some(vec![
                        target(&["TYPE", "METHOD", "FIELD"]),
                        runtime,
                        documented,
                    ]);
                }
                Stereotype => return Some(vec![runtime, target(&["ANNOTATION_TYPE"]), documented]),
                Typed => {
                    return Some(vec![
                        target(&["FIELD", "METHOD", "TYPE"]),
                        runtime,
                        documented,
                    ]);
                }
                Vetoed => return Some(vec![target(&["TYPE", "PACKAGE"]), runtime, documented]),
                Decorator => {
                    return Some(vec![
                        target(&["TYPE"]),
                        runtime,
                        documented,
                        RuntimeAnnotation {
                            descriptor: format!("L{};", Stereotype.name()),
                            elements: Default::default(),
                        },
                    ]);
                }
                Delegate => {
                    return Some(vec![target(&["FIELD", "PARAMETER"]), runtime, documented]);
                }
                CdiDefault | CdiAny => {
                    let qualifier = RuntimeAnnotation {
                        descriptor: format!("L{};", Qualifier.name()),
                        elements: Default::default(),
                    };
                    return Some(if class == CdiDefault {
                        vec![
                            target(&["TYPE", "METHOD", "PARAMETER", "FIELD"]),
                            runtime,
                            documented,
                            qualifier,
                        ]
                    } else {
                        vec![
                            qualifier,
                            runtime,
                            target(&["TYPE", "METHOD", "FIELD", "PARAMETER"]),
                            documented,
                        ]
                    });
                }
                Named | Singleton => {
                    let meta = if class == Named { Qualifier } else { Scope };
                    return Some(vec![
                        RuntimeAnnotation {
                            descriptor: format!("L{};", meta.name()),
                            elements: Default::default(),
                        },
                        documented,
                        runtime,
                    ]);
                }
                _ => {}
            }
            let retention = runtime;
            let target = target(&["TYPE"]);
            match class {
                HandlesTypes | MultipartConfig => vec![target, retention],
                HttpConstraint | HttpMethodConstraint => vec![documented, retention],
                ServletSecurity => vec![
                    RuntimeAnnotation {
                        descriptor: "Ljava/lang/annotation/Inherited;".into(),
                        elements: Default::default(),
                    },
                    documented,
                    target,
                    retention,
                ],
                _ => vec![target, retention, documented],
            }
        }
        Documented | Inherited | Repeatable | Retention | Target => {
            vec![
                documented,
                retention("RUNTIME"),
                target(&["ANNOTATION_TYPE"]),
            ]
        }
        Deprecated => {
            let mut targets = vec![
                "CONSTRUCTOR",
                "FIELD",
                "LOCAL_VARIABLE",
                "METHOD",
                "PACKAGE",
                "PARAMETER",
                "TYPE",
            ];
            if release >= 9 {
                targets.insert(5, "MODULE");
            }
            vec![documented, retention("RUNTIME"), target(&targets)]
        }
        FunctionalInterface => vec![documented, retention("RUNTIME"), target(&["TYPE"])],
        BeanProperty => vec![documented, target(&["METHOD"]), retention("RUNTIME")],
        JavaBean => vec![documented, target(&["TYPE"]), retention("RUNTIME")],
        BeanTransient => vec![target(&["METHOD"]), retention("RUNTIME")],
        DescriptorKey => vec![documented, target(&["METHOD"]), retention("RUNTIME")],
        MXBean => vec![documented, target(&["TYPE"]), retention("RUNTIME")],
        ConstructorProperties | ConstructorParameters => vec![documented, target(&["CONSTRUCTOR"]), retention("RUNTIME")],
        Serial => vec![target(&["METHOD", "FIELD"]), retention("SOURCE")],
        SupportedOptions | SupportedAnnotationTypes | SupportedSourceVersion => {
            vec![documented, target(&["TYPE"]), retention("RUNTIME")]
        }
        ProcessingGenerated => vec![documented, retention("SOURCE"), target(&[
            "PACKAGE", "TYPE", "METHOD", "CONSTRUCTOR", "FIELD", "LOCAL_VARIABLE", "PARAMETER"
        ])],
        SafeVarargs => vec![
            documented,
            retention("RUNTIME"),
            target(&["CONSTRUCTOR", "METHOD"]),
        ],
        Native => vec![documented, target(&["FIELD"]), retention("SOURCE")],
        Override => vec![target(&["METHOD"]), retention("SOURCE")],
        SuppressWarnings if release < 21 => {
            let mut targets = vec![
                "TYPE",
                "FIELD",
                "METHOD",
                "PARAMETER",
                "CONSTRUCTOR",
                "LOCAL_VARIABLE",
            ];
            if release >= 9 {
                targets.push("MODULE");
            }
            vec![target(&targets), retention("SOURCE")]
        }
        SuppressWarnings => vec![retention("SOURCE")],
        _ => return None,
    };
    Some(annotations)
}

pub(in crate::wasm::bytecode) fn dynamic<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const NAME_VALUE: u32 = 2;
    const LOADER: u32 = 3;
    const CLASS: u32 = 4;
    const BITS: u32 = 5;
    let mirror = linker.classes.load_builtin(Builtin::Class);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let chars_ref = HeapType::Concrete(chars);
    let read = linker.import(Import::DefinedClassAnnotations);
    let mut code = Vec::new();
    field(mirror, CLASS_ID, SUBJECT, &mut code);
    code.extend([
        W::LocalGet(QUERY),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType {
            nullable: true,
            heap_type: chars_ref,
        }))),
        W::RefNull(chars_ref),
        W::Else,
    ]);
    field(mirror, NAME, QUERY, &mut code);
    code.push(W::LocalSet(NAME_VALUE));
    code.extend(standard::text(NAME_VALUE, string, chars));
    code.extend([
        W::End,
        W::Call(read),
        W::LocalTee(BITS),
        W::I32Const(0),
        W::I32LtS,
        W::LocalGet(BITS),
        W::I32Const(ANNOTATION_DECLARED),
        W::I32And,
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(BITS),
        W::Return,
        W::End,
    ]);
    field(mirror, DEFINING_LOADER, SUBJECT, &mut code);
    code.push(W::LocalSet(LOADER));
    exceptions::open_catch(&mut code);
    load_named(NAME_VALUE, LOADER, CLASS, linker, &mut code)?;
    code.extend([
        W::LocalGet(CLASS),
        W::LocalGet(QUERY),
        W::RefEq,
        W::If(BlockType::Empty),
        W::LocalGet(BITS),
        W::Return,
        W::End,
        W::LocalGet(BITS),
        W::I32Const(!ANNOTATION_DECLARED),
        W::I32And,
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    code.push(W::LocalSet(CLASS));
    for missing in [
        Builtin::ClassNotFoundException,
        Builtin::NoClassDefFoundError,
    ] {
        let missing = linker.exception(missing);
        code.extend([
            W::LocalGet(CLASS),
            W::RefTestNonNull(HeapType::Concrete(missing)),
            W::If(BlockType::Empty),
            W::LocalGet(BITS),
            W::I32Const(!ANNOTATION_DECLARED),
            W::I32And,
            W::Return,
            W::End,
        ]);
    }
    code.extend([W::LocalGet(CLASS), W::Throw(TAG), W::End]);
    Ok((
        signature(mirror),
        Body::new([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32], code),
    ))
}
