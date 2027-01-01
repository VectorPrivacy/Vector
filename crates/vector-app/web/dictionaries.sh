#!/usr/bin/env bash
# Hunspell dictionaries for Vector Web's spelling, into web/www/dictionaries, which the app
# fetches from its own host by the browser's languages. From wooorm/dictionaries on npm, each
# with its licence beside it. Never fails a build: a missing language goes unchecked.
set -uo pipefail
cd "$(dirname "$0")"
out=www/dictionaries
registry="${VECTOR_NPM_REGISTRY:-https://registry.npmjs.org}"
mkdir -p "${out:?}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# name, npm package, version, the tarball's SHA-256
list='
en-US dictionary-en 4.0.0 160cba5e6c0230d43d70b0c929e498566ff2c3c4bcf840318d98ce28e31ee756
en-GB dictionary-en-gb 3.0.0 67b3ac7f78c31408927b9e4e4f55bbd6a338ae6596a5c09bd937e471694fa218
en-AU dictionary-en-au 3.0.0 7bc5a6519d14ac82f65478ea8f0be1f3a7dbb88740fc5bb08c69799e13787f1d
en-CA dictionary-en-ca 3.0.0 e38333de5903f0c7690b6f0eedbadad73e84fede0d8351f99e08c2c4a8231961
bg dictionary-bg 2.0.0 b62c02b9db8cd8b378ced3ec17d3d90fd989369c1918d28ee37e189c23de8865
ca dictionary-ca 3.0.0 55d185099d9c0ddbe5a9297247e844a835fe371bc766d013a6321dd212af6901
cs dictionary-cs 4.0.0 119518d93ea373c4976818dc5366e15c28590f85a635f3d1b5a1bc962461e97a
da dictionary-da 6.0.0 4fc4c6a355a9fdd6297a9366f7c236b5443aba6a3f5a4d4fc4c90ae73c63db24
de-DE dictionary-de 3.0.0 50b5640b33c276a49cc15f426f2d31ee5faf397f4a27e92b1678e77f43f8d14a
de-AT dictionary-de-at 3.0.0 d0945fe515da6b5de70c0979cc6e0aa044e6115497542e86b7c159fcac57de77
de-CH dictionary-de-ch 3.0.0 a8f1f15841d97712ef185a5c844db14af20b59aa9e366a53c412e26b98e54742
es dictionary-es 4.0.0 b46986527b23ff1a578d601db7f1e6dc80cc36b728fdcb6044b5212e12e202d5
es-MX dictionary-es-mx 2.0.0 89f26b9821ab0ebbca319c52ca875a87d8e2abbb56cae0f06c0940d51b5e54cd
et dictionary-et 2.0.0 783f912ea6afe2505fae3a45b34baf6f6987156af44217fb4f3a9169632da569
fa dictionary-fa 2.0.0 55a77ef8cf69e89faff627b72ec94f78bed72cca9a0f5ab216bf4d1e90d89b75
fr dictionary-fr 3.0.0 b20ab69249881bc36b1dcdfbfd2df226660a7cecc95f2cf122714008b491c78e
hr dictionary-hr 2.0.0 5053f80171ce2e2fd3813b3c183d80bb966afd3d3e6572d4c7812b3ab20720d2
hu dictionary-hu 3.0.0 6a98ce9777d63787fa224728a72e8b4e8f05355d0747eac404e0ebd229ec1a3b
is dictionary-is 2.0.0 31a2035a7bdfa414e230a3b023c9a0dbced317140bd35054f19b84b3bcd5cfb2
it dictionary-it 2.0.0 d004e1a9b9f41c262590164ba957bd75d376db8b9457e449b5dae60b4d020387
lt dictionary-lt 2.0.0 716802a271e00b274fc8ab0faa954462b35b35d12b4265c533b4eb9d659c050e
lv dictionary-lv 2.0.0 9b5d24c80f24be8b98026657b2963ae92a9662bcb62b2e1ef0367f75aee48c6a
nb dictionary-nb 3.0.0 48f8f690e286edb6f7e55170aedc5a944d64d4b374cbc10bc454c3ea9e73d6f0
nl dictionary-nl 2.0.0 4e041c4622e51aa4dc1fd3a2cc2816c43808b26edc0c51511d4f716cf022d936
pl dictionary-pl 2.0.0 03a119f53a76960dce47a7b8c801cc33c62aa9de0d9c9137c5fa77cc4f18325d
pt-BR dictionary-pt 4.0.0 644a05af5c6d2c16eea1093c7ac4c14b45637170cf5b3dd1c07ae0f13256b54d
pt-PT dictionary-pt-pt 2.0.0 91dfb9749a4221dcdd7a7dd9a0270ed1cf878fe5f93c65599a789dbfda2ced5c
ro dictionary-ro 3.0.0 8ba62190dd452deecb25357873d4c69d17731a6bd17adfe8577023c2029047e0
ru dictionary-ru 3.0.0 53fe1b0ff870c35b61dbc957116a15590458d145dbf89126ebf85a13adce0416
sk dictionary-sk 2.0.0 675e9dbbe9aec28c3f625790050389ef9ac27a35671efa5861536cf1074c347b
sl dictionary-sl 3.0.0 669c377e36c21967d9c44a81bd4db6861a0c0320588c3c57e890f77a93abbc2f
sr dictionary-sr 4.0.0 25c506a46b984227bdc1a64bfb2e8afd918fa9f84bfe1b28cc9619cc772ed53b
sv dictionary-sv 4.0.0 bbecca87cf98c9902d0cd1b0f9b373ac6d1410a78ade851ea453a7b922e7164f
uk dictionary-uk 4.0.0 f499681a55b1b0e6c046a902964c1044b28d519bc243bd69ff21d548cfa95e79
vi dictionary-vi 3.0.0 fa55870c5f1f710d1f32e7adcae919f69a3c578aee98274564e93174b2e7fa2f
'

sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

while read -r name package version sum; do
    [[ -n "$name" ]] || continue
    # Already unpacked from this very version.
    [[ "$(cat "$out/$name.sum" 2>/dev/null)" == "$sum" && -f "$out/$name.aff" && -f "$out/$name.dic" ]] && continue
    rm -rf "${work:?}/package"
    if curl -fsSL --retry 3 -o "$work/$name.tgz" "$registry/$package/-/$package-$version.tgz" \
        && [[ "$(sha256 "$work/$name.tgz")" == "$sum" ]] && tar -xzf "$work/$name.tgz" -C "$work"; then
        cp "$work/package/index.aff" "$out/$name.aff" && cp "$work/package/index.dic" "$out/$name.dic" \
            && cp "$work/package/$([[ -f "$work/package/license" ]] && echo license || echo readme.md)" "$out/$name.LICENSE" && echo "$sum" > "$out/$name.sum"
    else
        echo "warning: the $name dictionary couldn't be fetched; Vector Web won't check that language" >&2
    fi
done <<<"$list"

# Last, and naming only what is there.
for dic in "$out"/*.dic; do
    [[ -f "$dic" ]] && basename "$dic" .dic
done > "$out/index.txt"
echo "$(wc -l < "$out/index.txt") spelling dictionaries in web/$out"
