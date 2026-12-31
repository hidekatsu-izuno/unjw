#include <jni.h>
#include <stdatomic.h>

static _Atomic jint loads, unloads, reject;
static JavaVM *owner;
static jint version;

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    JNIEnv *env = NULL;
    ++loads;
    if (reject || reserved || (*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_8) != JNI_OK)
        return JNI_ERR;
    owner = vm;
    version = (*env)->GetVersion(env);
    return JNI_VERSION_1_8;
}

JNIEXPORT void JNICALL JNI_OnUnload(JavaVM *vm, void *reserved) {
    JNIEnv *env = NULL;
    if (vm != owner || reserved || (*vm)->GetEnv(vm, (void **)&env, version) != JNI_OK
            || (*env)->GetVersion(env) != version
            || (*env)->PushLocalFrame(env, 1) != JNI_OK) {
        unloads = -100;
        return;
    }
    (*env)->PopLocalFrame(env, NULL);
    ++unloads;
}

// Observe the same shared image from a separate FFM-only handle.
JNIEXPORT jint lifecycle(jint fail_next_load) {
    reject = fail_next_load;
    return loads * 10 + unloads;
}
