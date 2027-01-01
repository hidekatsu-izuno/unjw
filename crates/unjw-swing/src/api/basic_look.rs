//! Basic look-and-feel tables and auditory cues.
use super::*;
pub const AUDIO: &str = "javax/swing/plaf/basic/BasicLookAndFeel$AudioAction";
pub const AUDIO_INIT: &str =
    "(Ljavax/swing/plaf/basic/BasicLookAndFeel;Ljava/lang/String;Ljava/lang/String;)V";
pub const TABLE: &str = "(Ljavax/swing/UIDefaults;)V";
pub const LOAD: &str = "(Ljavax/swing/UIDefaults;[Ljava/lang/String;Z)V";
pub const CREATE: &str = "(Ljava/lang/Object;)Ljavax/swing/Action;";
pub const PLAY: &str = "(Ljavax/swing/Action;)V";
pub const EVENT: &str = "(Ljava/awt/event/ActionEvent;)V";
pub const CLIP: &str = "Ljavax/sound/sampled/Clip;";
pub const OWNER: &str = "Ljavax/swing/plaf/basic/BasicLookAndFeel;";
pub const UPDATE: &str = "(Ljavax/sound/sampled/LineEvent;)V";
pub fn handles(n: &str, k: &str) -> bool {
    n == AUDIO || n == laf::BASIC && k != "<init>"
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n == AUDIO {
        f.access = 0;
        f.super_class = Some(action::ACTION.into());
        f.interfaces.push("javax/sound/sampled/LineListener".into());
        for (k, d) in [
            ("owner", OWNER),
            ("audioResource", "Ljava/lang/String;"),
            ("audioBuffer", "[B"),
        ] {
            f.declare_field(PRIVATE, k, d);
        }
        f.declare_method(a, "<init>", AUDIO_INIT);
        f.declare_method(a, "actionPerformed", EVENT);
        f.declare_method(a, "update", UPDATE);
        return;
    }
    f.interfaces.push("java/io/Serializable".into());
    f.declare_field(TRANSIENT, "clipPlaying", CLIP);
    f.declare_field(
        TRANSIENT,
        "clipListener",
        "Ljavax/sound/sampled/LineListener;",
    );
    f.declare_method(a, "getDefaults", laf::GET_DEFAULTS);
    for k in ["initialize", "uninitialize"] {
        f.declare_method(a, k, "()V");
    }
    for (k, d) in [
        ("initClassDefaults", TABLE),
        ("initComponentDefaults", TABLE),
        ("initSystemColorDefaults", TABLE),
        ("loadSystemColors", LOAD),
        ("getAudioActionMap", "()Ljavax/swing/ActionMap;"),
        ("createAudioAction", CREATE),
        ("playSound", PLAY),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    f.declare_method(
        NATIVE,
        "cancelCurrentSound",
        "(Ljavax/sound/sampled/Clip;)V",
    );
}
