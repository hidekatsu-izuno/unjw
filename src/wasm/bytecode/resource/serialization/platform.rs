//! Wire descriptors and storage for supported platform classes.

use super::*;
pub(in crate::wasm::bytecode) use crate::wasm::bytecode::desktop::widgets::{layout_stream as layout, stream as component};
use crate::wasm::bytecode::cdi::Class::{SerializedBean, SerializedManager};
use crate::wasm::bytecode::{
    collections::enum_set::wire as enum_set,
    collections::{self, Class as Collection, random, uuid},
    concurrent::Class as Atomic,
    crypto::Class as CryptoClass,
    desktop::{Class as DesktopClass, color, color_space, numeric, point, rectangle},
    exceptions::io,
    text::Class as TextClass,
    language::{
        Class as LanguageClass,
        comparator::order,
        management::{
            Class as Management,
            jmx::{
                Class as Jmx, metadata as jmx_wire, notifications, openmbean::wire as open_wire,
            },
            rmi::wire as rmi_wire,
        },
    },
    stack_trace,
    zoned_date_time::Class as TimeClass,
};

pub(in crate::wasm::bytecode) type Fields = &'static [(&'static str, &'static str)];
pub(in crate::wasm::bytecode) const BIG_INTEGER: Builtin = Builtin::Crypto(CryptoClass::BigInteger);
pub(in crate::wasm::bytecode) const BIG_DECIMAL: Builtin = Builtin::Crypto(CryptoClass::BigDecimal);
const FRAME_I: Fields = &[("height", "I"), ("width", "I"), ("x", "I"), ("y", "I")];
const FRAME_F: Fields = &[("height", "F"), ("width", "F"), ("x", "F"), ("y", "F")];
const FRAME_D: Fields = &[("height", "D"), ("width", "D"), ("x", "D"), ("y", "D")];
const ROUND_F: Fields = &[("archeight", "F"), ("arcwidth", "F"), ("height", "F"), ("width", "F"), ("x", "F"), ("y", "F")];
const ROUND_D: Fields = &[("archeight", "D"), ("arcwidth", "D"), ("height", "D"), ("width", "D"), ("x", "D"), ("y", "D")];
pub(in crate::wasm::bytecode) const SEGMENTS: &str =
    "[Ljava/util/concurrent/ConcurrentHashMap$Segment;";
pub(in crate::wasm::bytecode) const REENTRANT_LOCK: Builtin = Builtin::Concurrent(Atomic::ReentrantLock);
pub(in crate::wasm::bytecode) const LIST_ELEMENTS: u32 = collections::ARRAY_LIST_ELEMENTS;
pub(in crate::wasm::bytecode) const LIST_SIZE: u32 = collections::ARRAY_LIST_SIZE;

pub(in crate::wasm::bytecode) const DESIGN_METRICS: Builtin = Builtin::Desktop(DesktopClass::FontDesignMetrics);
pub(in crate::wasm::bytecode) const POLYGON: Builtin = Builtin::Desktop(DesktopClass::Polygon);
pub(in crate::wasm::bytecode) const FONT_METRICS: Builtin = Builtin::Desktop(DesktopClass::FontMetrics);
pub(in crate::wasm::bytecode) const FONT: Builtin = Builtin::Desktop(DesktopClass::Font);
pub(in crate::wasm::bytecode) const AFFINE: Builtin = Builtin::Desktop(DesktopClass::AffineTransform);
pub(in crate::wasm::bytecode) const TRANSFORM_ATTRIBUTE: Builtin =
    Builtin::Desktop(DesktopClass::TransformAttribute);
pub(in crate::wasm::bytecode) const CHARACTER_ATTRIBUTE: Builtin =
    Builtin::Text(TextClass::CharacterAttribute);
pub(in crate::wasm::bytecode) const TEXT_ATTRIBUTE: Builtin =
    Builtin::Text(TextClass::TextAttribute);

pub(in crate::wasm::bytecode) const ICC_PROFILE:Builtin=Builtin::Desktop(crate::wasm::bytecode::desktop::Class::IccProfile);
pub(in crate::wasm::bytecode) const ICC_RESOLVED:u32=4;
pub(in crate::wasm::bytecode) const ICC_NAMES:[(&str,&str,i32);5]=[
    ("CS_sRGB","sRGB",1000),("CS_CIEXYZ","CIEXYZ",1001),("CS_PYCC","PYCC",1002),
    ("CS_GRAY","GRAY",1003),("CS_LINEAR_RGB","LINEAR_RGB",1004)
];

const ATTRIBUTE: Builtin =
    Builtin::Language(LanguageClass::Management(Management::Jmx(Jmx::Attribute)));
pub(in crate::wasm::bytecode) const OBJECT_NAME: Builtin =
    Builtin::Language(LanguageClass::Management(Management::ObjectName));
pub(in crate::wasm::bytecode) const NOTIFICATION: Builtin = Builtin::Language(
    LanguageClass::Management(Management::Jmx(Jmx::Notification)),
);
pub(in crate::wasm::bytecode) const RELATION_NOTIFICATION: Builtin =
    Builtin::Language(LanguageClass::Management(Management::Jmx(Jmx::Relation(
        crate::wasm::bytecode::language::management::jmx::relation::Class::RelationNotification,
    ))));

pub(in crate::wasm::bytecode) fn slot(builtin: Builtin, name: &str) -> Option<u32> {
    Some(match (builtin, name) {
        (random::OWNER, "seed") => random::SEED,
        (random::OWNER, "nextNextGaussian") => random::GAUSSIAN,
        (random::OWNER, "haveNextNextGaussian") => random::HAS_GAUSSIAN,
        (Builtin::ValueRange, "minSmallest") => 0,
        (Builtin::ValueRange, "minLargest") => 1,
        (Builtin::ValueRange, "maxSmallest") => 2,
        (Builtin::ValueRange, "maxLargest") => 3,
        (Builtin::WeekFields, "firstDayOfWeek") => 0,
        (Builtin::WeekFields, "minimalDays") => 1,
        (Builtin::ZonedDateTime(TimeClass::SystemClock | TimeClass::FixedClock), "zone")
        | (Builtin::ZonedDateTime(TimeClass::OffsetClock), "offset")
        | (Builtin::ZonedDateTime(TimeClass::TickClock), "tickNanos") => 0,
        (Builtin::ZonedDateTime(TimeClass::FixedClock), "instant")
        | (Builtin::ZonedDateTime(TimeClass::TickClock | TimeClass::OffsetClock), "baseClock") => 1,
        (Builtin::Concurrent(Atomic::AtomicBoolean | Atomic::AtomicInteger
            | Atomic::AtomicLong | Atomic::AtomicReference), "value") => 0,
        (Builtin::Concurrent(Atomic::AtomicIntegerArray | Atomic::AtomicLongArray
            | Atomic::AtomicReferenceArray), "array") => 0,
        (Builtin::Concurrent(Atomic::LinkedBlockingQueue), "capacity") => {
            crate::wasm::bytecode::concurrent::blocking_queue::CAPACITY
        }
        (Builtin::Collections(Collection::ConcurrentCollectionView), "map") => 0,
        (Builtin::Collections(Collection::ConcurrentKeySet), "value") => 1,
        (Builtin::Collections(Collection::TreeMapDescendingRange), "reverseComparator") => 2,
        (Builtin::Collections(Collection::ConcurrentSkipListSet), "m") => 0,
        (Builtin::Collections(Collection::CopyOnWriteArraySet), "al") => 0,
        (Builtin::Concurrent(Atomic::MapSegment), "loadFactor") => 5,
        (Builtin::Concurrent(Atomic::LockCondition | Atomic::LongCondition), "this$0") => 0,
        (Builtin::Concurrent(Atomic::Semaphore), "sync") => 0,
        (Builtin::Concurrent(Atomic::LinkedBlockingDeque), field) => {
            use crate::wasm::bytecode::concurrent::linked_blocking_deque as deque;
            match field {
                "capacity" => deque::CAPACITY,
                "lock" => deque::MUTEX,
                "notEmpty" => deque::NOT_EMPTY,
                "notFull" => deque::NOT_FULL,
                _ => return None,
            }
        }
        (Builtin::Concurrent(Atomic::QueuedSynchronizer | Atomic::LongSynchronizer), "state") => {
            crate::wasm::bytecode::concurrent::locks::DEPTH
        }
        (Builtin::Language(LanguageClass::Management(Management::Jmx(Jmx::Open(k)))), name) => {
            return open_wire::slot(k, name);
        }
        (Builtin::Language(LanguageClass::Management(Management::Rmi(k))), name) => {
            return rmi_wire::slot(k, name);
        }
        (ATTRIBUTE, "name") => 0,
        (ATTRIBUTE, "value") => 1,
        (NOTIFICATION, "sequenceNumber") => notifications::SEQUENCE,
        (NOTIFICATION, "timeStamp") => notifications::TIME,
        (NOTIFICATION, "message") => notifications::MESSAGE,
        (NOTIFICATION, "source") => notifications::SERIAL_SOURCE,
        (NOTIFICATION, "type") => notifications::TYPE,
        (NOTIFICATION, "userData") => notifications::USER_DATA,
        (RELATION_NOTIFICATION, "relationId") => 7,
        (RELATION_NOTIFICATION, "relationTypeName") => 8,
        (RELATION_NOTIFICATION, "relationObjName") => 9,
        (RELATION_NOTIFICATION, "roleName") => 10,
        (RELATION_NOTIFICATION, "unregisterMBeanList") => 11,
        (RELATION_NOTIFICATION, "newRoleValue") => 12,
        (RELATION_NOTIFICATION, "oldRoleValue") => 13,
        (
            Builtin::Serialization(super::Class::CdiClient)
            | Builtin::Cdi(SerializedBean | SerializedManager),
            "archive",
        ) => 0,
        (
            Builtin::Serialization(super::Class::CdiClient) | Builtin::Cdi(SerializedBean),
            "bean",
        ) => 1,
        (Builtin::Proxy, "h") => 0,
        (BIG_DECIMAL, "scale") => 1,
        (Builtin::Wrapper(_), "value") => 0,
        (Builtin::StackTraceElement, name) => return stack_trace::wire_slot(name),
        (Builtin::Collections(Collection::ArraysList), "a") => LIST_ELEMENTS,
        (Builtin::Collections(Collection::CollSer), "tag") => 0,
        (Builtin::Collections(Collection::SingletonMap), "k") => 0,
        (Builtin::Collections(Collection::SingletonMap), "v") => 1,
        (Builtin::Collections(Collection::Uuid), "leastSigBits") => uuid::LEAST,
        (Builtin::Collections(Collection::Uuid), "mostSigBits") => uuid::MOST,
        (owner @ (point::DIMENSION | point::INSETS), name) => return point::size_slot(owner, name),
        (FONT_METRICS | DESIGN_METRICS, "font") => 0,
        (FONT, "name") => 0,
        (FONT, "style") => 1,
        (FONT, "pointSize") => 2,
        (FONT, "size") => 4,
        (FONT, "fRequestedAttributes") => 6,
        (TRANSFORM_ATTRIBUTE, "transform") => 0,
        (color::CLASS, name) => return color::serial_slot(name),
        (numeric::CLASS, name) => return numeric::serial_slot(name),
        (color_space::SPACE | color_space::ICC, name) => return color_space::serial_slot(name),
        (CHARACTER_ATTRIBUTE, "name") => 0,
        // The stream orders fields by name, while Java2D stores columns.
        (AFFINE, "m00") => 0,
        (AFFINE, "m10") => 1,
        (AFFINE, "m01") => 2,
        (AFFINE, "m11") => 3,
        (AFFINE, "m02") => 4,
        (AFFINE, "m12") => 5,
        (component::LABEL | component::BUTTON | component::CHECKBOX | component::BAR | component::GROUP, _) =>
            return component::control_slot(builtin, name),
        (component::CONTAINER, _) => return component::container_slot(name),
        (component::ORDER_POLICY, "implicitDownCycleTraversal") => 0,
        (component::BASE_CLASS, _) => return component::slot(name),
        (component::DIRECTION, "orientation") => 0,
        (layout::FLOW | layout::GRID | layout::BORDER | layout::CELL, _) => return layout::slot(builtin, name),
        (POLYGON, "npoints") => 0,
        (POLYGON, "xpoints") => 1,
        (POLYGON, "ypoints") => 2,
        (POLYGON, "bounds") => 3,
        (rectangle::OWNER | rectangle::FLOAT | rectangle::DOUBLE
            | rectangle::ELLIPSE_FLOAT | rectangle::ELLIPSE_DOUBLE, name) => return rectangle::slot(name),
        (rectangle::ROUND_FLOAT | rectangle::ROUND_DOUBLE, name) => return rectangle::round_slot(name),
        (point::OWNER | point::FLOAT | point::DOUBLE, name) => return point::slot(name),
        (Builtin::Collections(Collection::SynchronizedCollection), "mutex") => 1,
        (Builtin::Collections(Collection::SynchronizedCollection), "c")
        | (Builtin::Collections(Collection::SynchronizedList), "list")
        | (Builtin::Collections(Collection::UnmodifiableCollection), "c")
        | (Builtin::Collections(Collection::UnmodifiableList), "list")
        | (Builtin::Collections(Collection::UnmodifiableMap), "m")
        | (Builtin::Collections(Collection::UnmodifiableSortedMap), "sm")
        | (Builtin::Collections(Collection::UnmodifiableNavigableMap), "nm")
        | (Builtin::Collections(Collection::UnmodifiableSortedSet), "ss")
        | (Builtin::Collections(Collection::UnmodifiableNavigableSet), "ns") => 0,
        (order::WRAPPER, "cmp") => 0,
        (Builtin::Collections(Collection::PriorityQueue), "size") => {
            collections::priority_queue::wire::WIRE_SIZE
        }
        (Builtin::Collections(Collection::PriorityQueue), "comparator") => {
            collections::priority_queue::wire::WIRE_ORDERING
        }
        (lambda::PROXY, name) => {
            return lambda::FIELDS
                .iter()
                .position(|&(n, _)| n == name)
                .map(|i| i as u32);
        }
        (Builtin::Concurrent(Atomic::LongAdderProxy | Atomic::DoubleAdderProxy), "value") => 0,
        (
            Builtin::Concurrent(Atomic::LongAccumulatorProxy | Atomic::DoubleAccumulatorProxy),
            name,
        ) => match name {
            "value" => 0,
            "function" => 1,
            "identity" => 2,
            _ => return None,
        },
        (Builtin::Language(LanguageClass::Management(Management::Jmx(k))), name) => {
            return jmx_wire::slot(k, name);
        }
        (enum_set::PROXY, "elementType") => enum_set::ELEMENT_TYPE,
        (enum_set::PROXY, "elements") => enum_set::ELEMENTS,
        (Builtin::Collections(Collection::LinkedHashMap), "accessOrder") => {
            collections::map::wire::WIRE_ACCESS_ORDER
        }
        (Builtin::IoException(io::Class::OptionalData), "eof") => io::OPTIONAL_EOF,
        (Builtin::IoException(io::Class::OptionalData), "length") => io::OPTIONAL_LENGTH,
        (Builtin::Crypto(CryptoClass::KeyRep), "type") => 0,
        (Builtin::Crypto(CryptoClass::KeyRep), "algorithm") => 1,
        (Builtin::Crypto(CryptoClass::KeyRep), "format") => 2,
        (Builtin::Crypto(CryptoClass::KeyRep), "encoded") => 3,
        (Builtin::Crypto(CryptoClass::SignedObject), "content") => 0,
        (Builtin::Crypto(CryptoClass::SignedObject), "signature") => 1,
        (Builtin::Crypto(CryptoClass::SignedObject), "thealgorithm") => 2,
        (Builtin::Crypto(CryptoClass::CertificateRep | CryptoClass::CertPathRep), "type") => 0,
        (Builtin::Crypto(CryptoClass::CertificateRep | CryptoClass::CertPathRep), "data") => 1,
        (Builtin::Crypto(CryptoClass::InterruptedIo), "bytesTransferred") => io::BYTES_TRANSFERRED,
        (Builtin::Crypto(CryptoClass::SealedObject), "encodedParams") => 0,
        (Builtin::Crypto(CryptoClass::SealedObject), "encryptedContent") => 1,
        (Builtin::Crypto(CryptoClass::SealedObject), "sealAlg") => 2,
        (Builtin::Crypto(CryptoClass::SealedObject), "paramsAlg") => 3,
        (Builtin::IoException(io::Class::InvalidClass), "classname") => io::INVALID_CLASS_NAME,
        (Builtin::IoException(io::Class::WriteAborted), "detail") => io::ABORT_DETAIL,
        _ => return None,
    })
}

pub(in crate::wasm::bytecode) struct Descriptor {
    pub uid: i64,
    pub fields: Fields,
    pub custom: bool,
}

const TRACE_8: Fields = &[
    ("lineNumber", "I"),
    ("declaringClass", "Ljava/lang/String;"),
    ("fileName", "Ljava/lang/String;"),
    ("methodName", "Ljava/lang/String;"),
];
const TRACE_9: Fields = &[
    ("format", "B"),
    ("lineNumber", "I"),
    ("classLoaderName", "Ljava/lang/String;"),
    ("declaringClass", "Ljava/lang/String;"),
    ("fileName", "Ljava/lang/String;"),
    ("methodName", "Ljava/lang/String;"),
    ("moduleName", "Ljava/lang/String;"),
    ("moduleVersion", "Ljava/lang/String;"),
];

pub(in crate::wasm::bytecode) fn descriptor(builtin: Builtin, release: u16) -> Option<Descriptor> {
    use Builtin::*;
    let (uid, fields, custom): (i64, Fields, bool) = match builtin {
        Language(LanguageClass::Management(Management::Jmx(Jmx::Open(k)))) => {
            return open_wire::descriptor(k);
        }
        Language(LanguageClass::Management(Management::Jmx(Jmx::Exception))) => {
            (350520924977331825, &[], false)
        }
        Language(LanguageClass::Management(Management::Rmi(k))) => return rmi_wire::descriptor(k),
        Crypto(CryptoClass::KeyRep) => (
            -4757683898830641853,
            &[("algorithm", "Ljava/lang/String;"), ("encoded", "[B"), ("format", "Ljava/lang/String;"), ("type", "Ljava/security/KeyRep$Type;")],
            false,
        ),
        Crypto(CryptoClass::SignedObject) => (
            720502720485447167,
            &[("content", "[B"), ("signature", "[B"), ("thealgorithm", "Ljava/lang/String;")],
            false,
        ),
        Crypto(CryptoClass::CertificateRep) => (
            -8563758940495660020,
            &[("data", "[B"), ("type", "Ljava/lang/String;")],
            false,
        ),
        Crypto(CryptoClass::CertPathRep) => (
            3015633072427920915,
            &[("data", "[B"), ("type", "Ljava/lang/String;")],
            false,
        ),
        Crypto(CryptoClass::InterruptedIo) => {
            (4020568460727500567, &[("bytesTransferred", "I")], false)
        }
        Crypto(CryptoClass::SocketTimeout) => (-8846654841826352300, &[], false),
        Crypto(CryptoClass::SslRmiClient) => (-8310631444933958385, &[], false),
        OBJECT_NAME => (1081892073854801359, &[], true),
        ATTRIBUTE => (
            2484220110589082382,
            &[
                ("name", "Ljava/lang/String;"),
                ("value", "Ljava/lang/Object;"),
            ],
            false,
        ),
        Beans(crate::wasm::bytecode::beans::Class::EventObject) => {
            (5516075349620653480, &[], false)
        }
        RELATION_NOTIFICATION => (
            -6871117877523310399,
            &[
                ("newRoleValue", "Ljava/util/List;"),
                ("oldRoleValue", "Ljava/util/List;"),
                ("relationId", "Ljava/lang/String;"),
                ("relationObjName", "Ljavax/management/ObjectName;"),
                ("relationTypeName", "Ljava/lang/String;"),
                ("roleName", "Ljava/lang/String;"),
                ("unregisterMBeanList", "Ljava/util/List;"),
            ],
            true,
        ),
        NOTIFICATION => (
            -7516092053498031989,
            &[
                ("sequenceNumber", "J"),
                ("timeStamp", "J"),
                ("message", "Ljava/lang/String;"),
                ("source", "Ljava/lang/Object;"),
                ("type", "Ljava/lang/String;"),
                ("userData", "Ljava/lang/Object;"),
            ],
            true,
        ),
        CloneNotSupportedException => (5195511250079656443, &[], false),
        SecurityException => (6878364983674394167, &[], false),
        Proxy => (
            -2222568056686623797,
            &[("h", "Ljava/lang/reflect/InvocationHandler;")],
            false,
        ),
        BIG_INTEGER => (
            -8287574255936472291,
            &[
                ("bitCount", "I"),
                ("bitLength", "I"),
                ("firstNonzeroByteNum", "I"),
                ("lowestSetBit", "I"),
                ("signum", "I"),
                ("magnitude", "[B"),
            ],
            true,
        ),
        BIG_DECIMAL => (
            6108874887143696463,
            &[("scale", "I"), ("intVal", "Ljava/math/BigInteger;")],
            true,
        ),
        Wrapper(_) | Number => {
            let binary_name = builtin.name().replace('/', ".");
            let &(_, uid, fields) = platform_descriptor(&binary_name)?;
            (uid, fields, false)
        }
        Throwable => (
            -3042686055658047285,
            &[
                ("cause", "Ljava/lang/Throwable;"),
                ("detailMessage", "Ljava/lang/String;"),
                ("stackTrace", "[Ljava/lang/StackTraceElement;"),
                ("suppressedExceptions", "Ljava/util/List;"),
            ],
            true,
        ),
        Error => (4980196508277280342, &[], false),
        AssertionError => (-5013299493970297370, &[], false),
        Exception => (-3387516993124229948, &[], false),
        RuntimeException => (-7034897190745766939, &[], false),
        IllegalArgumentException => (-5365630128856068164, &[], false),
        IllegalStateException => (-1848914673093119416, &[], false),
        UnsupportedOperationException => (-1242599979055084673, &[], false),
        NullPointerException => (5162710183389028792, &[], false),
        IOException => (7818375828146090155, &[], false),
        EOFException => (6433858223774886977, &[], false),
        UtfDataFormatException => (420743449228280612, &[], false),
        CharConversionException => (-8680016352018427031, &[], false),
        FileNotFoundException => (-897856973823710492, &[], false),
        IoException(io::Class::ObjectStream) => (7260898174833392607, &[], false),
        IoException(io::Class::StreamCorrupted) => (8983558202217591746, &[], false),
        IoException(io::Class::OptionalData) => (
            -8011121865681257820,
            &[("eof", "Z"), ("length", "I")],
            false,
        ),
        IoException(io::Class::NotSerializable) => (2906642554793891381, &[], false),
        IoException(io::Class::NotActive) => (-3893467273049808895, &[], false),
        IoException(io::Class::InvalidClass) => (
            -4333316296251054416,
            &[("classname", "Ljava/lang/String;")],
            false,
        ),
        IoException(io::Class::InvalidObject) => (3233174318281839583, &[], false),
        IoException(io::Class::WriteAborted) => (
            -3326426625597282442,
            &[("detail", "Ljava/lang/Exception;")],
            false,
        ),
        Collections(Collection::EmptyList) => (8842843931221139166, &[], false),
        ICC_PROFILE => (-3938515861990936766, &[("iccProfileSerializedDataVersion","I")],true),
        Desktop(crate::wasm::bytecode::desktop::Class::IccProfileRgb) => (8505067385152579334,&[],false),
        Desktop(crate::wasm::bytecode::desktop::Class::IccProfileGray) => (-1124721290732002649,&[],false),
        // Browser measurement caches are tied to a live page. Only the
        // inherited FontMetrics.font is persistent.
        Desktop(DesktopClass::BrowserFontMetrics) => (1, &[], false),
        DESIGN_METRICS => (
            4480069578560887773,
            &[
                ("ascent", "F"),
                ("descent", "F"),
                ("isAntiAliased", "Z"),
                ("leading", "F"),
                ("maxAdvance", "F"),
                ("serVersion", "I"),
                ("usesFractionalMetrics", "Z"),
                ("cache", "[I"),
                ("font", "Ljava/awt/Font;"),
                ("frcTx", "Ljava/awt/geom/AffineTransform;"),
                ("matrix", "[D"),
            ],
            true,
        ),
        FONT_METRICS => (1681126225205050147, &[("font", "Ljava/awt/Font;")], false),
        FONT => (
            -4206021311591459213,
            &[
                ("fontSerializedDataVersion", "I"),
                ("pointSize", "F"),
                ("size", "I"),
                ("style", "I"),
                ("fRequestedAttributes", "Ljava/util/Hashtable;"),
                ("name", "Ljava/lang/String;"),
            ],
            true,
        ),
        numeric::CLASS => (
            -8022764705923730308,
            &[
                ("key", "I"),
                ("mask", "I"),
                ("shapingRange", "Ljava/awt/font/NumericShaper$Range;"),
            ],
            true,
        ),
        color::CLASS => (
            118526816881161077,
            &[
                ("falpha", "F"),
                ("value", "I"),
                ("cs", "Ljava/awt/color/ColorSpace;"),
                ("frgbvalue", "[F"),
                ("fvalue", "[F"),
            ],
            false,
        ),
        color::SYSTEM => (4503142729533789064, &[], false),
        color_space::SPACE => (
            -409452704308689724,
            &[("numComponents", "I"), ("type", "I")],
            false,
        ),
        color_space::ICC => (
            3455889114070431483,
            &[
                ("needScaleInit", "Z"),
                ("diffMinMax", "[F"),
                ("invDiffMinMax", "[F"),
                ("maxVal", "[F"),
                ("minVal", "[F"),
                ("thisProfile", "Ljava/awt/color/ICC_Profile;"),
            ],
            false,
        ),
        AFFINE => (
            1330973210523860834,
            &[("m00", "D"), ("m01", "D"), ("m02", "D"), ("m10", "D"), ("m11", "D"), ("m12", "D")],
            true,
        ),
        TRANSFORM_ATTRIBUTE => (
            3356247357827709530,
            &[("transform", "Ljava/awt/geom/AffineTransform;")],
            true,
        ),
        CHARACTER_ATTRIBUTE => (-9142742483513960612, &[("name", "Ljava/lang/String;")], false),
        TEXT_ATTRIBUTE => (7744112784117861702, &[], false),
        point::DIMENSION => (4723952579491349524, &[("height", "I"), ("width", "I")], false),
        point::INSETS => (
            -2272572637695466749,
            &[("bottom", "I"), ("left", "I"), ("right", "I"), ("top", "I")],
            false,
        ),
        component::LABEL => (3094126758329070636, &[("alignment", "I"), ("text", "Ljava/lang/String;")], false),
        component::BAR => (
            8451667562882310543,
            &[("lineIncrement", "I"), ("maximum", "I"), ("minimum", "I"), ("orientation", "I"),
              ("pageIncrement", "I"), ("scrollbarSerializedDataVersion", "I"), ("value", "I"),
              ("visibleAmount", "I")],
            true,
        ),
        component::BUTTON => (
            -8774683716313001058,
            &[("buttonSerializedDataVersion", "I"), ("actionCommand", "Ljava/lang/String;"),
              ("label", "Ljava/lang/String;")],
            true,
        ),
        component::CHECKBOX => (
            7270714317450821763,
            &[("checkboxSerializedDataVersion", "I"), ("state", "Z"),
              ("group", "Ljava/awt/CheckboxGroup;"), ("label", "Ljava/lang/String;")],
            true,
        ),
        component::GROUP => (3729780091441768983, &[("selectedCheckbox", "Ljava/awt/Checkbox;")], false),
        component::CONTAINER => (4613797578919906343, component::CONTAINER_MEMBERS, true),
        Beans(crate::wasm::bytecode::beans::Class::Panel) => (-2728009084054400034, &[], false),
        component::ORDER_POLICY => (
            486933713763926351,
            &[("BACKWARD_TRAVERSAL", "I"), ("FORWARD_TRAVERSAL", "I"), ("implicitDownCycleTraversal", "Z")],
            false,
        ),
        Desktop(DesktopClass::DefaultFocusTraversalPolicy) => (8876966522510157497, &[], false),
        component::BASE_CLASS => (-7644114512714619750, component::MEMBERS, true),
        component::DIRECTION => (-4113291392143563828, &[("orientation", "I")], false),
        Desktop(DesktopClass::Canvas) => (-2284879212465893870, &[], false),
        layout::GRID => (
            -7411804673224730901,
            &[("cols", "I"), ("hgap", "I"), ("rows", "I"), ("vgap", "I")],
            false,
        ),
        layout::FLOW => (
            -7262534875583282631,
            &[
                ("align", "I"), ("alignOnBaseline", "Z"), ("hgap", "I"),
                ("newAlign", "I"), ("serialVersionOnStream", "I"), ("vgap", "I"),
            ],
            false,
        ),
        layout::BORDER => (
            -8658291919501921765,
            &[
                ("hgap", "I"), ("vgap", "I"),
                ("center", "Ljava/awt/Component;"), ("east", "Ljava/awt/Component;"),
                ("firstItem", "Ljava/awt/Component;"), ("firstLine", "Ljava/awt/Component;"),
                ("lastItem", "Ljava/awt/Component;"), ("lastLine", "Ljava/awt/Component;"),
                ("north", "Ljava/awt/Component;"), ("south", "Ljava/awt/Component;"),
                ("west", "Ljava/awt/Component;"),
            ],
            false,
        ),
        layout::CELL => (
            -1000070633030801713,
            &[
                ("anchor", "I"), ("fill", "I"), ("gridheight", "I"), ("gridwidth", "I"),
                ("gridx", "I"), ("gridy", "I"), ("ipadx", "I"), ("ipady", "I"),
                ("minHeight", "I"), ("minWidth", "I"), ("tempHeight", "I"),
                ("tempWidth", "I"), ("tempX", "I"), ("tempY", "I"),
                ("weightx", "D"), ("weighty", "D"), ("insets", "Ljava/awt/Insets;"),
            ],
            false,
        ),
        POLYGON => (
            -6460061437900069969,
            &[
                ("npoints", "I"),
                ("bounds", "Ljava/awt/Rectangle;"),
                ("xpoints", "[I"),
                ("ypoints", "[I"),
            ],
            false,
        ),
        rectangle::OWNER => (-4345857070255674764, FRAME_I, false),
        rectangle::FLOAT => (3798716824173675777, FRAME_F, false),
        rectangle::DOUBLE => (7771313791441850493, FRAME_D, false),
        rectangle::ELLIPSE_FLOAT => (-6633761252372475977, FRAME_F, false),
        rectangle::ELLIPSE_DOUBLE => (5555464816372320683, FRAME_D, false),
        rectangle::ROUND_FLOAT => (-3423150618393866922, ROUND_F, false),
        rectangle::ROUND_DOUBLE => (1048939333485206117, ROUND_D, false),
        point::OWNER => (-5276940640259749850, &[("x", "I"), ("y", "I")], false),
        point::FLOAT => (-2870572449815403710, &[("x", "F"), ("y", "F")], false),
        point::DOUBLE => (6150783262733311327, &[("x", "D"), ("y", "D")], false),
        Collections(Collection::Uuid) => (
            -4856846361193249489,
            &[("leastSigBits", "J"), ("mostSigBits", "J")],
            false,
        ),
        Collections(Collection::BitSet) => (7997698588986878753, &[("bits", "[J")], true),
        Collections(Collection::ArrayDeque) => (2340985798034038923, &[], true),
        Collections(Collection::Vector) => (
            -2767605614048989439,
            &[
                ("capacityIncrement", "I"),
                ("elementCount", "I"),
                ("elementData", "[Ljava/lang/Object;"),
            ],
            true,
        ),
        Collections(Collection::Stack) => (1224463164541339165, &[], false),
        Collections(Collection::HashSet) => (-5024744406713321676, &[], true),
        Collections(Collection::LinkedHashSet) => (-2851667679971038690, &[], false),
        Collections(Collection::PriorityQueue) => (
            -7720805057305804111,
            &[("size", "I"), ("comparator", "Ljava/util/Comparator;")],
            true,
        ),
        Collections(Collection::EnumMap) => (
            458661240069192865,
            &[("keyType", "Ljava/lang/Class;")],
            true,
        ),
        lambda::PROXY => (8025925345765570181, lambda::FIELDS, false),
        random::OWNER => (
            3905348978240129619,
            &[("haveNextNextGaussian", "Z"), ("nextNextGaussian", "D"), ("seed", "J")],
            true,
        ),
        Concurrent(Atomic::ThreadLocalRandom) => (
            -5851777807851030925,
            &[("initialized", "Z"), ("rnd", "J")],
            true,
        ),
        Concurrent(Atomic::AtomicInteger) => (6214790243416807050, &[("value", "I")], false),
        Concurrent(Atomic::AtomicLong) => (1927816293512124184, &[("value", "J")], false),
        Concurrent(Atomic::AtomicReference) => (
            -1848883965231344442,
            &[("value", "Ljava/lang/Object;")],
            false,
        ),
        Concurrent(Atomic::AtomicIntegerArray) => (2862133569453604235, &[("array", "[I")], false),
        Concurrent(Atomic::AtomicLongArray) => (-2308431214976778248, &[("array", "[J")], false),
        Concurrent(Atomic::AtomicReferenceArray) => (
            -6209656149925076980,
            &[("array", "[Ljava/lang/Object;")],
            false,
        ),
        Concurrent(Atomic::SyncWaitQueue) => (-858510627080488182, &[], false),
        Concurrent(Atomic::SyncFifoWaitQueue) => (-3623113410248163686, &[], false),
        Concurrent(Atomic::SyncLifoWaitQueue) => (-3633113410248163686, &[], false),
        Concurrent(Atomic::SynchronousQueue) => (
            -3223113410248163686,
            &[
                ("qlock", "Ljava/util/concurrent/locks/ReentrantLock;"),
                ("waitingConsumers", "Ljava/util/concurrent/SynchronousQueue$WaitQueue;"),
                ("waitingProducers", "Ljava/util/concurrent/SynchronousQueue$WaitQueue;"),
            ],
            true,
        ),
        Concurrent(Atomic::ArrayBlockingQueue) => (
            -817911632652898426,
            &[
                ("count", "I"),
                ("putIndex", "I"),
                ("takeIndex", "I"),
                ("items", "[Ljava/lang/Object;"),
                ("lock", "Ljava/util/concurrent/locks/ReentrantLock;"),
                ("notEmpty", "Ljava/util/concurrent/locks/Condition;"),
                ("notFull", "Ljava/util/concurrent/locks/Condition;"),
            ],
            true,
        ),
        Concurrent(Atomic::PriorityBlockingQueue) => (
            5595510919245408276,
            &[
                ("lock", "Ljava/util/concurrent/locks/ReentrantLock;"),
                ("notEmpty", "Ljava/util/concurrent/locks/Condition;"),
                ("q", "Ljava/util/PriorityQueue;"),
            ],
            true,
        ),
        Concurrent(Atomic::LinkedBlockingQueue) => (
            -6903933977591709194,
            &[
                ("capacity", "I"),
                ("count", "Ljava/util/concurrent/atomic/AtomicInteger;"),
                ("notEmpty", "Ljava/util/concurrent/locks/Condition;"),
                ("notFull", "Ljava/util/concurrent/locks/Condition;"),
                ("putLock", "Ljava/util/concurrent/locks/ReentrantLock;"),
                ("takeLock", "Ljava/util/concurrent/locks/ReentrantLock;"),
            ],
            true,
        ),
        Concurrent(Atomic::LinkedBlockingDeque) => (
            -387911632671998426,
            &[
                ("capacity", "I"),
                ("lock", "Ljava/util/concurrent/locks/ReentrantLock;"),
                ("notEmpty", "Ljava/util/concurrent/locks/Condition;"),
                ("notFull", "Ljava/util/concurrent/locks/Condition;"),
            ],
            true,
        ),
        Concurrent(Atomic::LockCondition) => (
            1173984872572414699,
            &[("this$0", "Ljava/util/concurrent/locks/AbstractQueuedSynchronizer;")],
            false,
        ),
        Concurrent(Atomic::LinkedTransferQueue) => (-3223113410248163686, &[], true),
        Concurrent(Atomic::ConcurrentLinkedDeque) => (876323262645176354, &[], true),
        Collections(Collection::ConcurrentLinkedQueue) => (196745693267521676, &[], true),
        Concurrent(Atomic::AtomicBoolean) => (4654671469794556979, &[("value", "I")], false),
        Concurrent(Atomic::LongAdderProxy) => (7249069246863182397, &[("value", "J")], false),
        Concurrent(Atomic::DoubleAdderProxy) => (7249069246863182397, &[("value", "D")], false),
        Concurrent(Atomic::LongAccumulatorProxy) => (
            7249069246863182397,
            &[
                ("identity", "J"),
                ("value", "J"),
                ("function", "Ljava/util/function/LongBinaryOperator;"),
            ],
            false,
        ),
        Concurrent(Atomic::DoubleAccumulatorProxy) => (
            7249069246863182397,
            &[
                ("identity", "J"),
                ("value", "D"),
                ("function", "Ljava/util/function/DoubleBinaryOperator;"),
            ],
            false,
        ),
        Cdi(SerializedManager) => (1, &[("archive", "I")], false),
        Serialization(super::Class::CdiClient) | Cdi(SerializedBean) => (
            1,
            &[("archive", "I"), ("bean", "Ljava/lang/String;")],
            false,
        ),
        ValueRange => (
            -7317881728594519368,
            &[
                ("maxLargest", "J"),
                ("maxSmallest", "J"),
                ("minLargest", "J"),
                ("minSmallest", "J"),
            ],
            false,
        ),
        WeekFields => (
            -1177360819670808121,
            &[("minimalDays", "I"), ("firstDayOfWeek", "Ljava/time/DayOfWeek;")],
            false,
        ),
        ZonedDateTime(TimeClass::SystemClock) => (
            6740630888130243051, &[("zone", "Ljava/time/ZoneId;")], false,
        ),
        ZonedDateTime(TimeClass::FixedClock) => (
            7430389292664866958,
            &[("instant", "Ljava/time/Instant;"), ("zone", "Ljava/time/ZoneId;")],
            false,
        ),
        ZonedDateTime(TimeClass::OffsetClock) => (
            2007484719125426256,
            &[("baseClock", "Ljava/time/Clock;"), ("offset", "Ljava/time/Duration;")],
            false,
        ),
        ZonedDateTime(TimeClass::TickClock) => (
            6504659149906368850,
            &[("tickNanos", "J"), ("baseClock", "Ljava/time/Clock;")],
            false,
        ),
        Serialization(super::Class::ZoneProxy) => (-8885321777449118786, &[], false),
        Serialization(super::Class::ChronoProxy) => (-6103370247208168577, &[], false),
        Serialization(super::Class::TimeProxy) => (-7683839454370182990, &[], false),
        enum_set::PROXY => (
            362491234563181265,
            &[
                ("elementType", "Ljava/lang/Class;"),
                ("elements", "[Ljava/lang/Enum;"),
            ],
            false,
        ),
        Collections(Collection::ArrayList) => (8683452581122892189, &[("size", "I")], true),
        Collections(Collection::ArraysList) => {
            (-2764017481108945198, &[("a", "[Ljava/lang/Object;")], false)
        }
        Collections(Collection::CollSer) if release >= 9 => {
            (6309168927139932177, &[("tag", "I")], true)
        }
        Collections(Collection::SingletonMap) => (
            -6979724477215052911,
            &[("k", "Ljava/lang/Object;"), ("v", "Ljava/lang/Object;")],
            false,
        ),
        Collections(Collection::SingletonList) => (
            3093736618740652951,
            &[("element", "Ljava/lang/Object;")],
            false,
        ),
        Collections(Collection::CopyOnWriteArrayList) => (8673264195747942595, &[], true),
        Collections(Collection::CopyOnWriteArraySet) => (
            5457747651344034263,
            &[("al", "Ljava/util/concurrent/CopyOnWriteArrayList;")],
            false,
        ),
        Collections(Collection::LinkedList) => (876323262645176354, &[], true),
        Collections(Collection::ConcurrentSkipListMap) => (
            -8627078645895051609,
            &[("comparator", "Ljava/util/Comparator;")],
            true,
        ),
        Collections(Collection::SkipListSubMap) => (
            -7647078645895051609,
            &[
                ("hiInclusive", "Z"),
                ("isDescending", "Z"),
                ("loInclusive", "Z"),
                ("hi", "Ljava/lang/Object;"),
                ("lo", "Ljava/lang/Object;"),
                ("m", "Ljava/util/concurrent/ConcurrentSkipListMap;"),
            ],
            false,
        ),
        Collections(Collection::ConcurrentSkipListSet) => (
            -2479143111061671589,
            &[("m", "Ljava/util/concurrent/ConcurrentNavigableMap;")],
            false,
        ),
        Collections(Collection::ConcurrentCollectionView) => (
            7249069246763182397,
            &[("map", "Ljava/util/concurrent/ConcurrentHashMap;")],
            false,
        ),
        Collections(Collection::ConcurrentKeySet) => (
            7249069246763182397,
            &[("value", "Ljava/lang/Object;")],
            false,
        ),
        Collections(Collection::ConcurrentValues | Collection::ConcurrentEntries) => {
            (2249069246763182397, &[], false)
        }
        Collections(Collection::ConcurrentHashMap) => (
            7249069246763182397,
            &[("segmentMask", "I"), ("segmentShift", "I"), ("segments", SEGMENTS)],
            true,
        ),
        Concurrent(Atomic::MapSegment) => (2249069246763182397, &[("loadFactor", "F")], false),
        REENTRANT_LOCK => (
            7373984872572414699,
            &[("sync", "Ljava/util/concurrent/locks/ReentrantLock$Sync;")],
            false,
        ),
        Concurrent(Atomic::StampedLock) => (-6001602636862214147, &[], false),
        Concurrent(Atomic::ReentrantReadWriteLock) => (
            -6992448646407690164,
            &[
                ("readerLock", "Ljava/util/concurrent/locks/ReentrantReadWriteLock$ReadLock;"),
                ("sync", "Ljava/util/concurrent/locks/ReentrantReadWriteLock$Sync;"),
                ("writerLock", "Ljava/util/concurrent/locks/ReentrantReadWriteLock$WriteLock;"),
            ],
            false,
        ),
        Concurrent(Atomic::ReadLock | Atomic::WriteLock) => (
            if builtin == Concurrent(Atomic::ReadLock) { -5992448646407690164 } else { -4992448646407690164 },
            &[("sync", "Ljava/util/concurrent/locks/ReentrantReadWriteLock$Sync;")],
            false,
        ),
        Concurrent(Atomic::ReadWriteSync) => (6317671515068378041, &[], false),
        Concurrent(Atomic::ReadWriteFairSync) => (-2274990926593161451, &[], false),
        Concurrent(Atomic::ReadWriteNonfairSync) => (-8159625535654395037, &[], false),
        Concurrent(Atomic::LockFairSync) => (-3000897897090466540, &[], false),
        Concurrent(Atomic::LockNonfairSync) => (7316153563782823691, &[], false),
        Concurrent(Atomic::LockSync) => (-5179523762034025860, &[], false),
        Concurrent(Atomic::Semaphore) => (
            -3222578661600680210,
            &[("sync", "Ljava/util/concurrent/Semaphore$Sync;")],
            false,
        ),
        Concurrent(Atomic::SemaphoreSync) => (1192457210091910933, &[], false),
        Concurrent(Atomic::SemaphoreFair) => (2014338818796000944, &[], false),
        Concurrent(Atomic::SemaphoreNonfair) => (-2694183684443567898, &[], false),
        Concurrent(Atomic::QueuedSynchronizer) => (7373984972572414691, &[("state", "I")], false),
        Concurrent(Atomic::LongSynchronizer) => (7373984972572414692, &[("state", "J")], false),
        Concurrent(Atomic::LongCondition) => (
            1173984872572414699,
            &[("this$0", "Ljava/util/concurrent/locks/AbstractQueuedLongSynchronizer;")],
            false,
        ),
        Concurrent(Atomic::OwnableSynchronizer) => (3737899427754241961, &[], false),
        Collections(Collection::HashMap) => (
            362498820763181265,
            &[("loadFactor", "F"), ("threshold", "I")],
            true,
        ),
        Collections(Collection::IdentityHashMap) => (8188218128353913216, &[("size", "I")], true),
        Collections(Collection::Hashtable) => (
            1421746759512286392,
            &[("loadFactor", "F"), ("threshold", "I")],
            true,
        ),
        Collections(Collection::LinkedHashMap) => {
            (3801124242820219131, &[("accessOrder", "Z")], false)
        }
        Collections(Collection::TreeMapRange) => (
            -2102997345730753016,
            &[
                ("fromStart", "Z"),
                ("hiInclusive", "Z"),
                ("loInclusive", "Z"),
                ("toEnd", "Z"),
                ("hi", "Ljava/lang/Object;"),
                ("lo", "Ljava/lang/Object;"),
                ("m", "Ljava/util/TreeMap;"),
            ],
            false,
        ),
        Collections(Collection::TreeMapAscendingRange) => (912986545866124060, &[], false),
        Collections(Collection::TreeMapDescendingRange) => (
            912986545866120460,
            &[("reverseComparator", "Ljava/util/Comparator;")],
            false,
        ),
        Collections(Collection::TreeMap) => (
            919286545866124006,
            &[("comparator", "Ljava/util/Comparator;")],
            true,
        ),
        Collections(Collection::TreeSet) => (-2479143000061671589, &[], true),
        order::REVERSE_NATURAL => (7207038068494060240, &[], false),
        order::WRAPPER => (4374092139857, &[("cmp", "Ljava/util/Comparator;")], false),
        order::CASE_INSENSITIVE => (8575799808933029326, &[], false),
        Collections(Collection::UnmodifiableMap) => {
            (-1034234728574286014, &[("m", "Ljava/util/Map;")], false)
        }
        Collections(Collection::UnmodifiableSortedMap) => (
            -8806743815996713206,
            &[("sm", "Ljava/util/SortedMap;")],
            false,
        ),
        Collections(Collection::UnmodifiableNavigableMap) => (
            -4858195264774772197,
            &[("nm", "Ljava/util/NavigableMap;")],
            false,
        ),
        Collections(Collection::UnmodifiableSet) => (-9215047833775013803, &[], false),
        Collections(Collection::UnmodifiableSortedSet) => (
            -4929149591599911165,
            &[("ss", "Ljava/util/SortedSet;")],
            false,
        ),
        Collections(Collection::UnmodifiableNavigableSet) => (
            -6027448201786391929,
            &[("ns", "Ljava/util/NavigableSet;")],
            false,
        ),
        Collections(Collection::EmptyNavigableSet) => (-6291252904449939134, &[], false),
        Collections(Collection::EmptyNavigableMap) => (-2239321462712562324, &[], false),
        Collections(Collection::UnmodifiableSequencedCollection) => {
            (-6060065079711684830, &[], false)
        }
        Collections(Collection::UnmodifiableSequencedSet) => (-2153469532349793522, &[], false),
        Collections(Collection::UnmodifiableSequencedMap) => (-8171676257373950636, &[], false),
        Collections(Collection::SynchronizedCollection) => (
            3053995032091335093,
            &[("c", "Ljava/util/Collection;"), ("mutex", "Ljava/lang/Object;")],
            true,
        ),
        Collections(Collection::SynchronizedList) => (
            -7754090372962971524,
            &[("list", "Ljava/util/List;")],
            release >= 21,
        ),
        Collections(Collection::SynchronizedRandomAccessList) => (1530674583602358482, &[], false),
        Collections(Collection::SynchronizedSet) => (487447009682186044, &[], false),
        Collections(Collection::UnmodifiableCollection) => (
            1820017752578914078,
            &[("c", "Ljava/util/Collection;")],
            false,
        ),
        Collections(Collection::UnmodifiableList) => {
            (-283967356065247728, &[("list", "Ljava/util/List;")], false)
        }
        StackTraceElement => (
            6992337162326171013,
            if release < 9 { TRACE_8 } else { TRACE_9 },
            false,
        ),
        Language(LanguageClass::Management(Management::Jmx(k))) => return jmx_wire::descriptor(k),
        Crypto(CryptoClass::SealedObject) => (
            4482838265551344752,
            &[
                ("encodedParams", "[B"),
                ("encryptedContent", "[B"),
                ("paramsAlg", "Ljava/lang/String;"),
                ("sealAlg", "Ljava/lang/String;"),
            ],
            false,
        ),
        _ => return None,
    };
    Some(Descriptor {
        uid,
        fields,
        custom,
    })
}

pub(in crate::wasm::bytecode) fn linked<R: Read + Seek>(
    class: u32,
    linker: &Linker<R>,
) -> Option<Descriptor> {
    if linker.classes.is_linked_proxy(class) {
        // A proxy has no serial fields of its own. Its handler belongs to Proxy.
        return Some(Descriptor {
            uid: 0,
            fields: &[],
            custom: false,
        });
    }
    descriptor(
        linker.classes.builtin(class)?,
        linker.classes.target_release(),
    )
}

pub(super) fn metadata<R: Read + Seek>(
    fields: Fields,
    linker: &mut Linker<R>,
) -> Result<(u32, Vec<W<'static>>)> {
    let member = linker.builtin_instance(MEMBER);
    let mut primitive_offset = 0;
    let mut reference_offset = 0;
    let mut code = Vec::new();
    for &(name, signature) in fields {
        let kind = signature.as_bytes()[0];
        let (mirror, offset) = if matches!(kind, b'L' | b'[') {
            let ty = if kind == b'[' {
                signature
            } else {
                &signature[1..signature.len() - 1]
            };
            let ty = linker.classes.load(ty)?;
            let offset = reference_offset;
            reference_offset += 1;
            (linker.class_mirror(ty).1, offset)
        } else {
            let primitive = Primitive::of(kind).expect("platform field type");
            let offset = primitive_offset;
            primitive_offset += named::width(kind);
            (linker.primitive_mirror(primitive).1, offset)
        };
        code.extend([
            W::Call(concat::word(name, linker)),
            W::Call(mirror),
            W::Call(concat::word(signature, linker)),
            W::I32Const(offset as i32),
            W::I32Const(0),
            W::StructNew(member),
        ]);
    }
    Ok((fields.len() as u32, code))
}
