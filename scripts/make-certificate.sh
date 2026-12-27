#!/bin/bash
# Makes the certificate that signs releases. Run it once, ever: see docs/release.md.
# Usage: scripts/make-certificate.sh folder-outside-the-repository
set -euo pipefail
DIR=${1:?Give a folder outside the repository}
umask 077
mkdir -p "$DIR"
[ ! -e "$DIR/lapstead.p12" ] || { echo "$DIR/lapstead.p12 exists already, keep using it." >&2; exit 1; }
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
cat > "$TMP/config" <<'CONFIG'
[req]
distinguished_name = name
x509_extensions = signing
prompt = no
[name]
CN = Lapstead Self-Signed
[signing]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
CONFIG
# The openssl of macOS: a .p12 made by newer ones can't be imported into a keychain.
/usr/bin/openssl req -x509 -newkey rsa:3072 -nodes -days 7300 -config "$TMP/config" -keyout "$TMP/key.pem" -out "$TMP/cert.pem" 2> /dev/null
/usr/bin/openssl rand -hex 24 > "$DIR/password.txt"
/usr/bin/openssl pkcs12 -export -name "Lapstead Self-Signed" -inkey "$TMP/key.pem" -in "$TMP/cert.pem" -passout "file:$DIR/password.txt" -out "$DIR/lapstead.p12"
echo "Made $DIR/lapstead.p12 and $DIR/password.txt. Keep a copy of both somewhere safe."
