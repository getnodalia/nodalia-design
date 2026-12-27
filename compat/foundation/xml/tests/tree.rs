// SPDX-License-Identifier: MIT
#[test]
fn importers_share_the_application_tree_type() {
    let _: foundation::El = nodalia_xml::parse(b"<doc>Tom &amp; Ana</doc>").unwrap();
    let _: nodalia_xml::El = foundation::parse(b"<doc/>").unwrap();
    assert!(nodalia_xml::parse(b"<doc></other>").is_err());
}
