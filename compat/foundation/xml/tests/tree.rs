// SPDX-License-Identifier: MIT
#[test]
fn importers_share_the_application_tree_type() {
    let _: foundation::El = nodalia_xml::parse(b"<doc>Tom &amp; Ana</doc>").unwrap();
    let _: nodalia_xml::El = foundation::parse(b"<doc/>").unwrap();
    let strict = nodalia_xml::Options::default().strict();
    let error: foundation::Error = strict.parse(b"<doc></other>").unwrap_err();
    assert!(matches!(error, nodalia_xml::Error::Syntax { .. }));
}

#[test]
fn importers_receive_the_vocabulary_prefix_for_aliased_elements() {
    use nodalia_xml::{Canonical, NsName, Options};

    let table = [("wp", "urn:drawing")];
    let element =
        |name: &NsName<'_>| (name.prefix == "wp" && name.local == "shape").then_some("wps");
    let canon = Canonical {
        element: Some(&element),
        ..Canonical::new(&table)
    };
    let root: foundation::El = Options::canonical(&canon)
        .parse(br#"<d:shape xmlns:d="urn:drawing"/>"#)
        .unwrap();
    assert_eq!(root.name, "wps:shape");
}
