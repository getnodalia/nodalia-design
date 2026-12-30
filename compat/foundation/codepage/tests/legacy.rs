// SPDX-License-Identifier: MIT
#[test]
fn old_documents_use_the_shared_decoder() {
    let bytes = b"Espa\xf1a 10\x80";
    assert_eq!(nodalia_codepage::decode(1252, bytes), "España 10€");
    assert_eq!(
        nodalia_codepage::decode(1252, bytes),
        foundation::decode(1252, bytes)
    );
}
