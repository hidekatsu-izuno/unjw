#include <jni.h>
#include <stdint.h>
#include <stdarg.h>
#include <errno.h>
#include <stdbool.h>

#ifdef UNJW_CHECK_JNI_TABLES
#include "jni-slots.h"
#endif

static JavaVM *vm;
static int64_t saved;

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *v, void *unused) {
    JNIEnv *env;
    if ((*v)->GetEnv(v, (void **)&env, JNI_VERSION_1_8) != JNI_OK) return JNI_ERR;
    vm = v;
    return JNI_VERSION_1_8;
}
#ifdef UNJW_CHECK_JNI_TABLES
JNIEXPORT jboolean JNICALL Java_NativeCallsProbe_tables(JNIEnv *env, jclass cls) {
    return matches_tables(env, vm) ? JNI_TRUE : JNI_FALSE;
}
#endif
JNIEXPORT jint JNICALL Java_NativeLoaderProbe_00024Child_owned(JNIEnv *env, jclass cls) {
    return 42;
}
JNIEXPORT jint JNICALL Java_NativeCallsProbe_add_1values(JNIEnv *env, jclass cls, jint x, jint y) {
    return x + y;
}
JNIEXPORT jlong JNICALL Java_NativeCallsProbe_combine(JNIEnv *env, jobject obj, jlong x, jint y) {
    jclass cls = (*env)->GetObjectClass(env, obj);
    return (*env)->IsInstanceOf(env, obj, cls) ? x + y : -1;
}
JNIEXPORT jint JNICALL Java_NativeCallsProbe_overloaded__I(JNIEnv *env, jclass cls, jint x) {
    return x * 2;
}
JNIEXPORT jdouble JNICALL Java_NativeCallsProbe_overloaded__D(JNIEnv *env, jclass cls, jdouble x) {
    return x * 0.5;
}
JNIEXPORT void JNICALL Java_NativeCallsProbe_remember(JNIEnv *env, jclass cls, jlong value) {
    saved = value;
}
JNIEXPORT jboolean JNICALL Java_NativeCallsProbe_references(JNIEnv *env, jclass cls) {
    JavaVM *seen = NULL;
    jobject local = (*env)->NewLocalRef(env, cls);
    jboolean ok = (*env)->GetJavaVM(env, &seen) == JNI_OK && seen == vm && seen != NULL
        && (*env)->GetVersion(env) >= JNI_VERSION_1_8 && !(*env)->ExceptionCheck(env)
        && (*env)->IsSameObject(env, cls, local)
        && (*env)->GetObjectRefType(env, local) == JNILocalRefType;
    (*env)->DeleteLocalRef(env, local);
    if (!ok || (*env)->EnsureLocalCapacity(env, 0) != JNI_OK
            || (*env)->EnsureLocalCapacity(env, 64) != JNI_OK) return JNI_FALSE;
    if ((*env)->PushLocalFrame(env, 4) != JNI_OK) return JNI_FALSE;
    jobject first = (*env)->NewLocalRef(env, cls);
    if ((*env)->PushLocalFrame(env, 2) != JNI_OK) return JNI_FALSE;
    jobject second = (*env)->NewLocalRef(env, first);
    (*env)->DeleteLocalRef(env, first);
    jobject result = (*env)->PopLocalFrame(env, second);
    if (!result || !(*env)->IsSameObject(env, result, cls)) return JNI_FALSE;
    result = (*env)->PopLocalFrame(env, result);
    if (!result || !(*env)->IsSameObject(env, result, cls)) return JNI_FALSE;
    (*env)->DeleteLocalRef(env, result);
    if ((*env)->PushLocalFrame(env, 1) != JNI_OK) return JNI_FALSE;
    return (*env)->NewLocalRef(env, NULL) == NULL && (*env)->PopLocalFrame(env, NULL) == NULL;
}
JNIEXPORT int32_t probe_tick(int32_t amount) {
    static int32_t value;
    value += amount;
    return value;
}
JNIEXPORT int32_t probe_errno(int32_t code) {
    saved = code;
    errno = code;
    return code + 1;
}
JNIEXPORT double probe_variadic(int count, ...) {
    va_list args;
    va_start(args, count);
    double result = 0;
    if (count == 2) {
        result = va_arg(args, int);
        result += va_arg(args, double);
    }
    va_end(args);
    return result;
}
JNIEXPORT int32_t probe_add(int32_t a, int32_t b) { return a + b; }
JNIEXPORT double probe_mixed(int64_t a, float b, double c) { return a + b + c; }
JNIEXPORT int16_t probe_narrow(bool flag, int8_t b, uint16_t ch) { return flag ? b - ch : 0; }
JNIEXPORT void probe_set(int64_t value) { saved = value; }
JNIEXPORT int64_t probe_get(void) { return saved; }
