// SPDX-License-Identifier: MIT
use nodalia_i18n::{Embedded, I18n};

#[test]
fn language_selected_by_the_app_works_in_an_old_view() {
    static CATALOGS: &Embedded = &[("es", "\tOpen\tAbrir\n", "")];
    let (catalog, errors): (foundation::I18n, _) = I18n::new(CATALOGS, &["es"]);
    assert!(errors.is_empty());
    let lang: nodalia_i18n::Lang = catalog.match_tag("es_ES.UTF-8").unwrap();
    assert_eq!(catalog.t(lang, "Open"), "Abrir");
}

#[cfg(feature = "collate")]
#[test]
fn collator_is_forwarded() {
    assert_eq!(
        std::any::TypeId::of::<nodalia_i18n::Collator>(),
        std::any::TypeId::of::<foundation::Collator>()
    );
}
