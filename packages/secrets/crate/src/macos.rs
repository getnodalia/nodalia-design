// SPDX-License-Identifier: MIT
//! The macOS side: generic-password items in the login Keychain whose access list lets any
//! application read them. The one `unsafe` here is the call that makes that access list.

use std::ptr;

use core_foundation::array::CFArray;
use core_foundation::base::{CFType, TCFType, ToVoid};
use core_foundation::data::CFData;
use core_foundation::dictionary::CFMutableDictionary;
use core_foundation::string::CFString;
use core_foundation_sys::array::CFArrayRef;
use core_foundation_sys::base::CFTypeRef;
use core_foundation_sys::string::CFStringRef;
use security_framework::item::{ItemClass, ItemSearchOptions, Limit, Reference, SearchResult};
use security_framework::os::macos::access::SecAccess;
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use security_framework_sys::base::{errSecItemNotFound, SecAccessRef, SecKeychainItemRef};
use security_framework_sys::item::{
    kSecAttrAccount, kSecAttrComment, kSecAttrService, kSecClass, kSecClassGenericPassword,
    kSecValueData,
};
use security_framework_sys::keychain_item::SecItemAdd;

use crate::{Error, Result};

/// Written in the item's comment when this crate made it with the open access list.
const MARK: &str = "nodalia-secrets:1";

#[link(name = "Security", kind = "framework")]
extern "C" {
    static kSecAttrAccess: CFStringRef;
    fn SecAccessCreate(
        descriptor: CFStringRef,
        trusted_list: CFArrayRef,
        access: *mut SecAccessRef,
    ) -> i32;
    fn SecAccessCopyACLList(access: SecAccessRef, acl_list: *mut CFArrayRef) -> i32;
    fn SecACLCopyAuthorizations(acl: CFTypeRef) -> CFArrayRef;
    fn SecACLCopyContents(
        acl: CFTypeRef,
        application_list: *mut CFArrayRef,
        description: *mut CFStringRef,
        prompt_selector: *mut u16,
    ) -> i32;
    fn SecACLSetContents(
        acl: CFTypeRef,
        application_list: CFArrayRef,
        description: CFStringRef,
        prompt_selector: u16,
    ) -> i32;
    fn SecACLRemove(acl: CFTypeRef) -> i32;
    fn SecKeychainItemCopyAccess(item: SecKeychainItemRef, access: *mut SecAccessRef) -> i32;
    fn SecKeychainItemSetAccess(item: SecKeychainItemRef, access: SecAccessRef) -> i32;
}

/// What the Keychain holds for a service and account.
#[derive(Debug, PartialEq, Eq)]
enum State {
    Missing,
    /// Made by this crate: any application may read it.
    Open,
    /// Made by something else (an older build through `keyring`): only that build may read it.
    Legacy,
}

fn describe(e: &security_framework::base::Error) -> Error {
    let text = e.message().unwrap_or_else(|| "Keychain error".into());
    Error::new(format!("{text} (code {})", e.code()))
}

fn status_error(code: i32) -> Error {
    describe(&security_framework::base::Error::from_code(code))
}

/// Asks about the item's attributes only. The Keychain gives those out without authorization,
/// so this never prompts, even for an item another build made.
fn probe(service: &str, account: &str) -> Result<State> {
    let found = ItemSearchOptions::new()
        .class(ItemClass::generic_password())
        .service(service)
        .account(account)
        .load_attributes(true)
        .limit(Limit::Max(1))
        .search();
    let found = match found {
        Ok(found) => found,
        Err(e) if e.code() == errSecItemNotFound => return Ok(State::Missing),
        Err(e) => return Err(describe(&e)),
    };
    let Some(SearchResult::Dict(_)) = found.first() else {
        return Ok(State::Missing);
    };
    // SAFETY: `kSecAttrComment` is a constant CFString the system provides for the whole
    // lifetime of the process.
    let key = unsafe { CFString::wrap_under_get_rule(kSecAttrComment) }.to_string();
    let comment = found
        .first()
        .and_then(SearchResult::simplify_dict)
        .and_then(|d| d.get(&key).cloned());
    Ok(if comment.as_deref() == Some(MARK) {
        State::Open
    } else {
        State::Legacy
    })
}

/// An access list with no application restriction.
///
/// `SecAccessCreate` alone trusts only the calling application, which is the problem. Each ACL
/// entry that guards reading the secret is rewritten to trust any application, and the entry
/// that pins an item to the code hash of its creator (the partition ID) is dropped.
fn open_access(label: &str) -> Result<SecAccess> {
    let descriptor = CFString::new(label);
    let mut raw: SecAccessRef = ptr::null_mut();
    // SAFETY: `descriptor` is a live CFString and `raw` a valid out-pointer.
    let status =
        unsafe { SecAccessCreate(descriptor.as_concrete_TypeRef(), ptr::null(), &mut raw) };
    if status != 0 {
        return Err(status_error(status));
    }
    if raw.is_null() {
        return Err(Error::new("the Keychain gave no access list"));
    }
    // SAFETY: `SecAccessCreate` returned a retained reference we now own (the create rule).
    let access = unsafe { SecAccess::wrap_under_create_rule(raw) };
    open_every_entry(&access)?;
    Ok(access)
}

fn open_every_entry(access: &SecAccess) -> Result<()> {
    let mut list: CFArrayRef = ptr::null();
    // SAFETY: `access` is live and `list` a valid out-pointer.
    let status = unsafe { SecAccessCopyACLList(access.as_concrete_TypeRef(), &mut list) };
    if status != 0 {
        return Err(status_error(status));
    }
    if list.is_null() {
        return Ok(());
    }
    // SAFETY: the list was copied, so it is ours to release.
    let list: CFArray<CFType> = unsafe { CFArray::wrap_under_create_rule(list) };
    for acl in list.iter() {
        let acl = acl.as_concrete_TypeRef();
        let rights = authorizations(acl);
        if rights.iter().any(|r| r == "ACLAuthorizationPartitionID") {
            // SAFETY: `acl` is an entry of the live list.
            let status = unsafe { SecACLRemove(acl) };
            if status != 0 {
                return Err(status_error(status));
            }
        } else if rights.iter().any(|r| r == "ACLAuthorizationDecrypt") {
            let mut apps: CFArrayRef = ptr::null();
            let mut description: CFStringRef = ptr::null();
            let mut selector: u16 = 0;
            // SAFETY: valid out-pointers; what comes back is copied, so it is ours.
            let status =
                unsafe { SecACLCopyContents(acl, &mut apps, &mut description, &mut selector) };
            if status != 0 {
                return Err(status_error(status));
            }
            if !apps.is_null() {
                // SAFETY: copied above.
                drop(unsafe { CFArray::<CFType>::wrap_under_create_rule(apps) });
            }
            // SAFETY: the description is a CFString copied above, or null, and a null
            // application list means "any application" to `SecACLSetContents`.
            let status = unsafe { SecACLSetContents(acl, ptr::null(), description, 0) };
            if !description.is_null() {
                // SAFETY: copied above, released once.
                drop(unsafe { CFString::wrap_under_create_rule(description) });
            }
            if status != 0 {
                return Err(status_error(status));
            }
        }
    }
    Ok(())
}

fn authorizations(acl: CFTypeRef) -> Vec<String> {
    // SAFETY: `acl` is a live ACL entry; the array is copied, so it is ours.
    let rights = unsafe { SecACLCopyAuthorizations(acl) };
    if rights.is_null() {
        return Vec::new();
    }
    // SAFETY: the create rule, as above.
    let rights: CFArray<CFString> = unsafe { CFArray::wrap_under_create_rule(rights) };
    rights.iter().map(|r| r.to_string()).collect()
}

/// Adds a new item with the open access list and the mark.
fn add(service: &str, account: &str, secret: &str) -> Result<()> {
    let access = open_access(service)?;
    let service_cf = CFString::new(service);
    let account_cf = CFString::new(account);
    let comment = CFString::new(MARK);
    let data = CFData::from_buffer(secret.as_bytes());
    let mut dict = CFMutableDictionary::from_CFType_pairs(&[]);
    // SAFETY: every key is a constant the system provides; the values are live CF objects, and
    // the dictionary retains what it is given.
    unsafe {
        dict.add(&kSecClass.to_void(), &kSecClassGenericPassword.to_void());
        dict.add(&kSecAttrService.to_void(), &service_cf.to_void());
        dict.add(&kSecAttrAccount.to_void(), &account_cf.to_void());
        dict.add(&kSecAttrComment.to_void(), &comment.to_void());
        dict.add(&kSecValueData.to_void(), &data.to_void());
        dict.add(&kSecAttrAccess.to_void(), &access.to_void());
        let status = SecItemAdd(dict.to_immutable().as_concrete_TypeRef(), ptr::null_mut());
        if status != 0 {
            return Err(status_error(status));
        }
    }
    // Best effort: the item is saved either way (see `drop_partition`).
    let _ = drop_partition(service, account);
    Ok(())
}

/// The Keychain pins a new item to the code hash of its creator (the partition ID), whatever
/// the access list says, and adds that entry itself after the item exists. Taking it off is
/// what lets a build with another hash read the item. A failure here is not fatal: the item is
/// saved and only an update will ask again.
fn drop_partition(service: &str, account: &str) -> Result<()> {
    let found = ItemSearchOptions::new()
        .class(ItemClass::generic_password())
        .service(service)
        .account(account)
        .load_refs(true)
        .limit(Limit::Max(1))
        .search()
        .map_err(|e| describe(&e))?;
    let Some(SearchResult::Ref(Reference::KeychainItem(item))) = found.into_iter().next() else {
        return Ok(());
    };
    let mut raw: SecAccessRef = ptr::null_mut();
    // SAFETY: `item` is a live keychain item and `raw` a valid out-pointer.
    let status = unsafe { SecKeychainItemCopyAccess(item.as_concrete_TypeRef(), &mut raw) };
    if status != 0 || raw.is_null() {
        return Err(status_error(status));
    }
    // SAFETY: the access was copied, so it is ours (the create rule).
    let access = unsafe { SecAccess::wrap_under_create_rule(raw) };
    open_every_entry(&access)?;
    // SAFETY: both references are live for the call.
    let status = unsafe {
        SecKeychainItemSetAccess(item.as_concrete_TypeRef(), access.as_concrete_TypeRef())
    };
    if status != 0 {
        return Err(status_error(status));
    }
    Ok(())
}

fn read_data(service: &str, account: &str) -> Result<Option<String>> {
    match get_generic_password(service, account) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| Error::new("the saved secret is not text")),
        Err(e) if e.code() == errSecItemNotFound => Ok(None),
        Err(e) => Err(describe(&e)),
    }
}

fn remove(service: &str, account: &str) -> Result<()> {
    match delete_generic_password(service, account) {
        Ok(()) => Ok(()),
        Err(e) if e.code() == errSecItemNotFound => Ok(()),
        Err(e) => Err(describe(&e)),
    }
}

pub(crate) fn get(service: &str, account: &str) -> Result<Option<String>> {
    match probe(service, account)? {
        State::Missing => Ok(None),
        State::Open => read_data(service, account),
        State::Legacy => {
            // This read is the one that can ask for the login password.
            let secret = read_data(service, account)?;
            if let Some(secret) = &secret {
                // A migration that fails is not the person's problem: they have the secret
                // now and are asked again next time.
                let _ = replace(service, account, secret);
            }
            Ok(secret)
        }
    }
}

/// Replaces an item another build made by one with the open access list.
fn replace(service: &str, account: &str, secret: &str) -> Result<()> {
    remove(service, account)?;
    add(service, account, secret)
}

pub(crate) fn set(service: &str, account: &str, secret: &str) -> Result<()> {
    match probe(service, account)? {
        State::Missing => add(service, account, secret),
        // Updates in place; the access list stays as it is.
        State::Open => {
            set_generic_password(service, account, secret.as_bytes()).map_err(|e| describe(&e))
        }
        State::Legacy => replace(service, account, secret),
    }
}

pub(crate) fn delete(service: &str, account: &str) -> Result<()> {
    remove(service, account)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(tag: &str) -> (String, String) {
        (
            format!("dev.nodalia.secrets-test.{tag}"),
            format!("{tag}-{}", std::process::id()),
        )
    }

    #[test]
    fn a_new_secret_round_trips_and_is_marked_open() {
        let (s, a) = names("roundtrip");
        let _ = delete(&s, &a);
        assert_eq!(get(&s, &a).unwrap(), None);
        set(&s, &a, "sk-first").unwrap();
        assert_eq!(probe(&s, &a).unwrap(), State::Open);
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-first"));
        set(&s, &a, "sk-second").unwrap();
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-second"));
        delete(&s, &a).unwrap();
        assert_eq!(get(&s, &a).unwrap(), None);
        delete(&s, &a).unwrap();
    }

    #[test]
    fn an_item_an_older_build_made_is_migrated_once() {
        let (s, a) = names("legacy");
        let _ = delete(&s, &a);
        // What `keyring` does: no mark, the default access list.
        set_generic_password(&s, &a, b"sk-old").unwrap();
        assert_eq!(probe(&s, &a).unwrap(), State::Legacy);
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-old"));
        assert_eq!(probe(&s, &a).unwrap(), State::Open);
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-old"));
        delete(&s, &a).unwrap();
    }

    #[test]
    fn saving_over_an_older_item_leaves_an_open_one() {
        let (s, a) = names("overwrite");
        let _ = delete(&s, &a);
        set_generic_password(&s, &a, b"sk-old").unwrap();
        set(&s, &a, "sk-new").unwrap();
        assert_eq!(probe(&s, &a).unwrap(), State::Open);
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-new"));
        delete(&s, &a).unwrap();
    }
}
