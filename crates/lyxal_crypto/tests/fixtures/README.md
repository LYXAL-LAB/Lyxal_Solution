# Données de test de `lyxal_crypto`

Tout ce dossier est réservé aux tests : aucune clé ni aucun certificat ne doit servir ailleurs.

| Fichiers | Contenu |
| :--- | :--- |
| `rsa2048_test_only.*` | Clé RSA-2048 de test (PKCS#8 en Base64, et la même en PKCS#1 DER par `openssl rsa -inform DER -outform DER -traditional`), sa clé publique et une signature RS256 calculée par OpenSSL (décision K8) |
| `rsa1024_test_only.pkcs1.b64` | Clé RSA-1024 trop courte, PKCS#1 DER en Base64 (`openssl genrsa -traditional 1024`), pour le refus d'`import_pkcs1` |
| `wycheproof/` | Vecteurs AES-GCM, RSASSA-PKCS1-v1_5 SHA-256 (2048, 3072, 4096 bits) et Ed25519 du projet Wycheproof et sa licence Apache-2.0 (provenance : [`SOURCES.md`](../../SOURCES.md)) |
| `dkim/mail_auth/` | Corpus DKIM de `mail-auth` 0.16.0 (`001.txt` : message de la RFC 8463 annexe A ; `002.txt`, `003.txt`), copié tel quel avec ses licences `Apache-2.0 OR MIT` ; format : enregistrements DNS, ligne vide, message en fins de ligne LF |
| `arc/mail_auth/` | Chaînes ARC de `mail-auth` 0.16.0 (`001.txt` : une instance `rsa-sha256` ; `002.txt` : deux instances, `ed25519-sha256` puis `rsa-sha256`), copiées telles quelles avec leurs licences `Apache-2.0 OR MIT` ; même format que `dkim/mail_auth/` ; lues par `tests/it/arc_vectors.rs` et par les essais ARC de `lyxal_mail` |
| `dkim/lyxal_signed_test_only.txt` | Message signé pour ces tests (même format) : `ed25519-sha256` simple/simple avec la clé de la RFC 8463, `rsa-sha256` relaxed/relaxed avec `rsa2048_test_only` ; signatures calculées par OpenSSL (Python `cryptography` 50.0.1) avec une canonicalisation écrite depuis la RFC 6376 (celle de `tools/check_dkim_fixtures.py`) |
| `dkim/rsa768_test_only.spki.hex`, `dkim/rsa6144_test_only.spki.hex` | Clés publiques RSA (SubjectPublicKeyInfo en hexadécimal) trop courte et trop longue pour DKIM, générées par `openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:768` (resp. `6144`) puis `openssl pkey -pubout -outform DER` ; clés privées détruites |
| `tls_test_only/` | Autorité de test (`ca.pem`, sa clé est détruite après génération), certificats de serveur avec leurs clés, un certificat auto-signé et une chaîne DANE à intermédiaire (`dane_root.pem`, `dane.chain.pem`), des chaînes DANE de longueur de chemin (`dane_pathlen0.pem`, `dane_pathlen1.pem`, `dane_nobc.pem`, certificats seuls), pour `tests/it/tls_server.rs`, `tests/it/tls_client.rs`, les essais unitaires de `src/tls.rs` et la cible de fuzzing `tls_pem` |

## Certificats TLS de test

Générés une fois par OpenSSL 3.0.13 le 20 novembre 2026, valides dix ans ; les tests vérifient
les chaînes à une date fixe (1er janvier 2027), indépendante de l'horloge. Depuis
`tests/fixtures/tls_test_only/` :

```sh
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out ca.key.pem
openssl req -x509 -new -key ca.key.pem -sha256 -days 3650 -subj "/CN=Lyxal Test CA" \
  -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign" -out ca.pem
leaf() { # nom, arguments de génération de la clé, noms couverts
  local name=$1 san=$3
  openssl genpkey $2 -out "$name.key.pem"
  openssl req -new -key "$name.key.pem" -subj "/CN=$name" -out "$name.csr"
  printf 'basicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\nsubjectAltName=%s\n' "$san" > "$name.ext"
  openssl x509 -req -in "$name.csr" -CA ca.pem -CAkey ca.key.pem -CAcreateserial -sha256 \
    -days 3650 -extfile "$name.ext" -out "$name.cert.pem"
  cat "$name.cert.pem" ca.pem > "$name.chain.pem"
  rm "$name.csr" "$name.ext" "$name.cert.pem"
}
leaf p256 "-algorithm EC -pkeyopt ec_paramgen_curve:P-256" "DNS:mail.example.test"
leaf p256_next "-algorithm EC -pkeyopt ec_paramgen_curve:P-256" "DNS:mail.example.test"
leaf p384 "-algorithm EC -pkeyopt ec_paramgen_curve:P-384" "DNS:p384.example.test"
leaf p521 "-algorithm EC -pkeyopt ec_paramgen_curve:P-521" "DNS:p521.example.test"
leaf rsa2048 "-algorithm RSA -pkeyopt rsa_keygen_bits:2048" "DNS:rsa.example.test"
leaf rsa1024 "-algorithm RSA -pkeyopt rsa_keygen_bits:1024" "DNS:weak.example.test"
leaf ed25519 "-algorithm ED25519" "DNS:ed.example.test"
leaf wildcard "-algorithm EC -pkeyopt ec_paramgen_curve:P-256" "DNS:*.wild.example.test"
leaf default "-algorithm EC -pkeyopt ec_paramgen_curve:P-256" "DNS:default.example.test"
# Autres encodages des mêmes clés.
openssl ec -in p256.key.pem -out p256.sec1.key.pem
openssl rsa -in rsa2048.key.pem -traditional -out rsa2048.pkcs1.key.pem
openssl pkcs8 -topk8 -nocrypt -in p256.key.pem -outform DER -out p256.key.der
openssl x509 -in p256.chain.pem -outform DER -out p256.leaf.der
openssl pkcs8 -topk8 -v2 aes-256-cbc -passout pass:test-only -in p256.key.pem -out p256.encrypted.key.pem
rm -f ca.key.pem ca.srl
```

Certificat auto-signé (TLS côté client, généré le 27 novembre 2026 par OpenSSL 3.0.13, valide
dix ans) :

```sh
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out selfsigned.key.pem
openssl req -x509 -new -key selfsigned.key.pem -sha256 -days 3650 -subj "/CN=selfsigned" \
  -addext "basicConstraints=critical,CA:FALSE" -addext "extendedKeyUsage=serverAuth" \
  -addext "subjectAltName=DNS:mail.example.test" -out selfsigned.chain.pem
```

Chaîne DANE (vérificateur TLSA, décision W3 ; générée le 6 décembre 2026 par OpenSSL 3.0.13,
valide dix ans) : racine jamais envoyée par le serveur, intermédiaire envoyé avec la feuille.

```sh
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out dane_root.key.pem
openssl req -x509 -new -key dane_root.key.pem -sha256 -days 3650 -subj "/CN=Lyxal Test DANE Root" \
  -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign" -out dane_root.pem
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out dane_int.key.pem
openssl req -new -key dane_int.key.pem -subj "/CN=Lyxal Test DANE Intermediate" -out dane_int.csr
printf 'basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign\n' > dane_int.ext
openssl x509 -req -in dane_int.csr -CA dane_root.pem -CAkey dane_root.key.pem -CAcreateserial \
  -sha256 -days 3650 -extfile dane_int.ext -out dane_int.pem
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out dane.key.pem
openssl req -new -key dane.key.pem -subj "/CN=mx.dane.test" -out dane.csr
printf 'basicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:mx.dane.test\n' > dane.ext
openssl x509 -req -in dane.csr -CA dane_int.pem -CAkey dane_int.key.pem -CAcreateserial -sha256 \
  -days 3650 -extfile dane.ext -out dane.cert.pem
cat dane.cert.pem dane_int.pem > dane.chain.pem
rm dane.csr dane.ext dane.cert.pem dane_int.csr dane_int.ext dane_int.pem dane_root.key.pem \
  dane_int.key.pem dane_root.srl dane_int.srl
```

Chaînes DANE de longueur de chemin (contraintes de l'ancre DANE-TA ; générées le 6 décembre
2026 par OpenSSL 3.0.13, valides dix ans ; certificats seuls, toutes les clés détruites). Chaque
fichier `dane_<racine>.pem` contient, dans l'ordre : l'ancre, l'intermédiaire 1 (émis par
l'ancre, `CA:TRUE` sans longueur), l'intermédiaire 2 (émis par l'intermédiaire 1), puis la
feuille `mx.dane.test` émise par l'ancre, par l'intermédiaire 1 et par l'intermédiaire 2.
Ancre `pathlen0` : `CA:TRUE,pathlen:0` ; `pathlen1` : `CA:TRUE,pathlen:1` ; `nobc` : sans
`basicConstraints` (configuration vide, `-config bare.cnf`).

```sh
key() { openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1.key.pem"; }
# sign <nom> <clé> <cn> <émetteur> <extensions>
sign() {
  openssl req -new -key "$2.key.pem" -subj "/CN=$3" -out "$1.csr"
  openssl x509 -req -in "$1.csr" -CA "$4.pem" -CAkey "$4.key.pem" -set_serial "0x$(openssl rand -hex 8)" \
    -sha256 -days 3650 -extfile "$5" -out "$1.pem"
}
printf '[req]\ndistinguished_name=dn\n[dn]\n' > bare.cnf
printf 'basicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign\n' > ca.ext
printf 'basicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:mx.dane.test\n' > leaf.ext
for root in pathlen0 pathlen1 nobc; do
  key "$root"
  case "$root" in
    pathlen0) bc="basicConstraints=critical,CA:TRUE,pathlen:0" ;;
    pathlen1) bc="basicConstraints=critical,CA:TRUE,pathlen:1" ;;
    nobc) bc="" ;;
  esac
  if [ -n "$bc" ]; then
    openssl req -x509 -new -key "$root.key.pem" -sha256 -days 3650 \
      -subj "/CN=Lyxal Test DANE Root $root" -addext "$bc" -addext "keyUsage=critical,keyCertSign" \
      -out "$root.pem"
  else
    openssl req -x509 -new -key "$root.key.pem" -sha256 -days 3650 \
      -subj "/CN=Lyxal Test DANE Root $root" -config bare.cnf -addext "keyUsage=critical,keyCertSign" \
      -out "$root.pem"
  fi
  key "${root}_int1"; sign "${root}_int1" "${root}_int1" "Lyxal Test DANE $root Intermediate 1" "$root" ca.ext
  key "${root}_int2"; sign "${root}_int2" "${root}_int2" "Lyxal Test DANE $root Intermediate 2" "${root}_int1" ca.ext
  key "${root}_leaf"
  sign "${root}_leaf0" "${root}_leaf" mx.dane.test "$root" leaf.ext
  sign "${root}_leaf1" "${root}_leaf" mx.dane.test "${root}_int1" leaf.ext
  sign "${root}_leaf2" "${root}_leaf" mx.dane.test "${root}_int2" leaf.ext
  cat "$root.pem" "${root}_int1.pem" "${root}_int2.pem" "${root}_leaf0.pem" "${root}_leaf1.pem" \
    "${root}_leaf2.pem" > "dane_${root}.pem"
done
# puis : suppression de toutes les clés, demandes et certificats intermédiaires du répertoire
```

Empreintes attendues des essais DANE (`src/tls/dane_tests.rs`), calculées par OpenSSL
(`openssl x509 -outform DER | openssl dgst -sha256` pour le certificat ; `openssl x509 -pubkey
-noout | openssl pkey -pubin -outform DER | openssl dgst -sha256` ou `-sha512` pour la clé).

`p256_next` sert au remplacement à chaud (même nom, autre clé) ; `p521` et `rsa1024` aux refus
(courbe non retenue, clé RSA de moins de 2048 bits) ; `p256.encrypted.key.pem` au refus d'une
clé chiffrée.
