#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then
    set -- ImageSpecifierProbe ImageFactoriesProbe ImagePairsProbe TextFieldProbe TextFormatIdentityProbe TemporalBuilderExtensionsProbe TemporalAccessorFormatProbe LocalizedZoneProbe PlatformPropertiesProbe TimerProbe DynamicFactoryProbe \
        JmxMonitorFieldsProbe StaxNamedFactoryProbe XmlFactoryErrorsProbe XmlDsigFactoryProbe CertificateGapsProbe \
        DsaParametersProbe DhParametersProbe CrlCriteriaProbe KeyStoreFileProbe ParameterServiceProbe DigestOutputStreamProbe SecurityValuesProbe KeyStoreEntriesProbe KeyProviderProbe \
        SecurityProvidersProbe SecurityCausesProbe SecuritySpecsProbe CertificateCriteriaProbe \
        MinimalStageProbe ConcurrentKeySetProbe ConcurrentListSetViewsProbe ExecutorAdaptersProbe PerTaskExecutorProbe ForkPoolExtensionsProbe ForkPoolTimeoutProbe ForkCompensationProbe ForkBulkInterruptProbe ForkPressureProbe ForkCancelDrainProbe \
        BlockingDequeContractProbe ThreadRandomStreamsProbe ConcurrentMapRangeProbe ConcurrentQueueBulkProbe \
        SqlDiagnosticsProbe LinkedTransferQueueProbe TransferIteratorProbe SubmissionPublisherProbe SwitchBootstrapProbe BufferPoolProbe ReflectDeclarationsProbe StringConcatFactoryProbe ModuleCompositionProbe ModuleTextProbe ModuleBindProbe ModuleExportsProbe ModuleLayerProbe \
        ModuleControllerProbe LockConditionsProbe LoggingManagerProbe LoggingHandlersProbe LoggingDestinationProbe \
        SerializedZoneProbe ZoneCustomRulesProbe ZoneHistoryProbe ZoneProviderProbe ZoneSavingsProbe \
        ClassFileEnumsProbe DynamicBuildProbe MemberBuildProbe ClassBuildProbe CustomAttributeProbe ClassReaderProbe ClassFileDebugOptionsProbe ClassFileOptionsProbe ClassFilePoolProbe CryptoRemainingProbe EncryptedOidProbe \
        NullCipherProbe CipherStreamsProbe CryptoProviderProbe XmlDsigSpecProbe XmlKeyInfoProbe
    if [[ $(uname -s) == Linux ]]; then
        set -- "$@" PlatformResourcesProbe
    fi
    if [[ ${UNJW_TEST_LOG_SOCKET:-0} == 1 ]]; then
        set -- "$@" SelectorCancellationProbe
    fi
fi
failed=0
for probe in "$@"; do
    classes="$work/$probe"
    if [[ $probe == SecurityProvidersProbe ]]; then
        javac --release 25 -d "$classes" tests/fixtures/{SecurityProvidersProbe,OpenSslAgreementProbe,JcaDigestSignatureProbe,JceServicesProbe}.java
    elif [[ $probe == CustomAttributeProbe ]]; then
        javac --release 25 -g -d "$classes" "tests/fixtures/$probe.java"
        # Reuse real attribute bodies and lengths at five different locations.
        python3 - "$classes" <<'PYTHON'
from pathlib import Path
import sys
root = Path(sys.argv[1])
data = (root / 'CustomAttributeProbe$Sample.class').read_bytes()
for old, new in [(b'SourceFile', b'MyAttrName'), (b'Signature', b'MyPayload'),
                 (b'LineNumberTable', b'MyLineNumberTab')]:
    assert len(old) == len(new) and data.count(old) == 1
    data = data.replace(old, new)
(root / 'custom.bin').write_bytes(data)
PYTHON
    elif [[ $probe == ClassReaderProbe ]]; then
        javac --release 25 -d "$classes" "tests/fixtures/$probe.java"
        cp "$classes/"'ClassReaderProbe$Sample.class' "$classes/reader.bin"
    elif [[ $probe == ClassFileDebugOptionsProbe ]]; then
        javac --release 25 -g -d "$classes" "tests/fixtures/$probe.java"
        # ClassLoader returns virtual .class resources. Preserve the original
        # debug tables as ordinary input data for the ClassFile parser.
        cp "$classes/"'ClassFileDebugOptionsProbe$Sample.class' "$classes/debug.bin"
    else
        javac --release 25 -d "$classes" "tests/fixtures/$probe.java"
    fi
    jar cfe "$classes.jar" "$probe" -C "$classes" .
    runner=()
    reference=()
    flags=()
    args=()
    if [[ $probe == PlatformResourcesProbe ]]; then
        mkdir -p "$work/ref-files" "$work/guest-files"
        reference=("$work/ref-files")
        flags=(--allow-dir "$work/guest-files::/files")
        args=(-- /files)
    fi
    if [[ $probe == KeyStoreFileProbe ]]; then
        mkdir -p "$work/stores"
        printf 'invalid' > "$work/stores/bad.bin"
        for type in JKS PKCS12; do
            file=one.bin
            if [[ $type == PKCS12 ]]; then file=two.bin; fi
            keytool -genkeypair -alias probe -keyalg EC -dname CN=probe -validity 2 \
                -keystore "$work/stores/$file" -storetype "$type" -storepass changeit -keypass changeit \
                > "$work/keytool.log" 2>&1 || { cat "$work/keytool.log" >&2; exit 1; }
        done
        reference=("$work/stores")
        flags=(--allow-dir "$work/stores::/stores")
        args=(-- /stores)
    fi
    if [[ $probe == ClassFileOptionsProbe ]]; then
        mkdir -p "$work/cf-temp"
        flags=(--allow-dir "$work/cf-temp::/tmp")
    fi
    if [[ $probe == LoggingDestinationProbe ]]; then
        mkdir -p "$work/reference" "$work/guest"
        reference=("$work/reference")
        flags=(--allow-dir "$work/guest::/logs")
        args=(-- /logs)
        if [[ ${UNJW_TEST_LOG_SOCKET:-0} == 1 ]]; then
            runner=(python3 tests/fixtures/log_socket.py)
        fi
    fi
    "${runner[@]}" java -jar "$classes.jar" "${reference[@]}" >"$work/expected"
    if "${runner[@]}" target/debug/unjw run --java-version 25 "${flags[@]}" "$classes.jar" "${args[@]}" >"$work/actual" &&
       diff -u "$work/expected" "$work/actual"; then
        echo "PASS $probe"
    else
        echo "FAIL $probe" >&2
        failed=1
    fi
done
exit "$failed"
