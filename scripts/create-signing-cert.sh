#!/bin/sh
# Create a self-signed code-signing certificate in the login keychain. Builds
# signed with it keep one identity, so macOS keeps the permissions granted to
# Doorman across rebuilds. Asks for your password once, to trust it.
set -eu
name="Doorman Local Signing"
keychain="$HOME/Library/Keychains/login.keychain-db"
if security find-certificate -c "$name" "$keychain" >/dev/null 2>&1; then
    echo "$name already exists"
    exit 0
fi
dir=$(mktemp -d)
trap 'trash "$dir"' EXIT
# The system LibreSSL writes a PKCS#12 file that `security import` reads.
openssl=/usr/bin/openssl
"$openssl" req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=$name" \
    -addext "basicConstraints=critical,CA:false" \
    -addext "keyUsage=critical,digitalSignature" \
    -addext "extendedKeyUsage=critical,codeSigning" \
    -keyout "$dir/key.pem" -out "$dir/cert.pem" 2>/dev/null
"$openssl" pkcs12 -export -inkey "$dir/key.pem" -in "$dir/cert.pem" \
    -passout pass:transient -out "$dir/identity.p12"
security import "$dir/identity.p12" -k "$keychain" -P transient -T /usr/bin/codesign
security add-trusted-cert -r trustRoot -p codeSign -k "$keychain" "$dir/cert.pem"
echo "Created $name"
