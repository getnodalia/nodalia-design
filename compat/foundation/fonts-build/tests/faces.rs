// SPDX-License-Identifier: MIT
use std::any::TypeId;

#[test]
fn embedded_and_web_faces_keep_their_types() {
    assert_eq!(
        TypeId::of::<nodalia_fonts_build::EmbeddedFace>(),
        TypeId::of::<foundation::EmbeddedFace>()
    );
    assert_eq!(
        TypeId::of::<nodalia_fonts_build::ServedFace>(),
        TypeId::of::<foundation::ServedFace>()
    );
    assert!(nodalia_fonts_build::CJK_SCRIPTS.contains(&"Jpan"));
}
