#!/usr/bin/env bash
# Exercise an isolated test CA. No network or system trust-store changes.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
openssl req -new -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=TestRoot \
    -addext basicConstraints=critical,CA:TRUE -out root.pem -keyout root.key 2>keygen.log
openssl req -new -newkey rsa:2048 -nodes -subj /CN=TestTimestamp -out tsa.csr -keyout tsa.key 2>>keygen.log
printf '%s\n' 'basicConstraints=critical,CA:FALSE' 'keyUsage=critical,digitalSignature' \
    'extendedKeyUsage=critical,timeStamping' >ext
openssl x509 -req -in tsa.csr -CA root.pem -CAkey root.key -set_serial 2 -days 1 -sha256 -extfile ext -out tsa.pem
echo 01 >serial
cat >tsa.conf <<'EOF'
[tsa]
default_tsa = test
[test]
crypto_device = builtin
other_policies = 1.2.3.4.2
serial = serial
signer_cert = tsa.pem
signer_key = tsa.key
signer_digest = sha256
certs = root.pem
default_policy = 1.2.3.4.1
digests = sha256
accuracy = secs:1
ordering = no
tsa_name = yes
ess_cert_id_chain = no
ess_cert_id_alg = sha256
EOF
printf 'test signature bytes' >signature
openssl ts -query -data signature -sha256 -cert -out request
openssl ts -reply -config tsa.conf -queryfile request -token_out -out token
openssl ts -verify -in token -token_in -CAfile root.pem -data signature
if [[ ${1:-} == --fixture-only ]]; then exit 0; fi
testbin=${1:?supply absolute path of the unjw Rust test executable}
for trust in yes no; do
    file=$work/root.pem
    if [[ $trust == no ]]; then file=$work/missing.pem; fi
    SSL_CERT_FILE="$file" SSL_CERT_DIR="$work" UNJW_TEST_TIMESTAMP="$work" UNJW_TEST_TRUST="$trust" \
        "$testbin" --ignored jar_timestamp_fixture --nocapture | tee result
    grep -q '1 passed' result
done
