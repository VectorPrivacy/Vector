//! The login Keychain, which macOS keeps sealed under the user's login password. Items are made
//! readable by any app of this user: an ad-hoc signed build changes identity at every update, so
//! an ACL naming the app would ask for the login password after each one.

use std::ffi::c_void;
use std::ptr;

use zeroize::Zeroizing;

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFDataRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFMutableDictionaryRef = *mut c_void;
type SecAccessRef = *mut c_void;
type SecACLRef = *mut c_void;
type OSStatus = i32;
type CFIndex = isize;

const ERR_SEC_ITEM_NOT_FOUND: OSStatus = -25300;
const ERR_SEC_DUPLICATE_ITEM: OSStatus = -25299;
const UTF8: u32 = 0x0800_0100;

#[repr(C)]
struct DictCallbacks([u8; 0]);

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: DictCallbacks;
    static kCFTypeDictionaryValueCallBacks: DictCallbacks;
    static kCFBooleanTrue: CFTypeRef;
    fn CFDictionaryCreateMutable(alloc: CFTypeRef, cap: CFIndex, keys: *const DictCallbacks, values: *const DictCallbacks) -> CFMutableDictionaryRef;
    fn CFDictionarySetValue(dict: CFMutableDictionaryRef, key: CFTypeRef, value: CFTypeRef);
    fn CFStringCreateWithBytes(alloc: CFTypeRef, bytes: *const u8, len: CFIndex, encoding: u32, external: u8) -> CFStringRef;
    fn CFDataCreate(alloc: CFTypeRef, bytes: *const u8, len: CFIndex) -> CFDataRef;
    fn CFDataGetLength(data: CFDataRef) -> CFIndex;
    fn CFDataGetBytePtr(data: CFDataRef) -> *const u8;
    fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, index: CFIndex) -> CFTypeRef;
    fn CFRelease(cf: CFTypeRef);
}

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: CFStringRef;
    static kSecClassGenericPassword: CFStringRef;
    static kSecAttrService: CFStringRef;
    static kSecAttrAccount: CFStringRef;
    static kSecAttrLabel: CFStringRef;
    static kSecAttrAccess: CFStringRef;
    static kSecValueData: CFStringRef;
    static kSecReturnData: CFStringRef;
    fn SecItemAdd(attributes: CFDictionaryRef, result: *mut CFTypeRef) -> OSStatus;
    fn SecItemCopyMatching(query: CFDictionaryRef, result: *mut CFTypeRef) -> OSStatus;
    fn SecItemDelete(query: CFDictionaryRef) -> OSStatus;
    fn SecAccessCreate(descriptor: CFStringRef, trusted: CFArrayRef, access: *mut SecAccessRef) -> OSStatus;
    fn SecAccessCopyACLList(access: SecAccessRef, list: *mut CFArrayRef) -> OSStatus;
    fn SecACLCopyContents(acl: SecACLRef, apps: *mut CFArrayRef, description: *mut CFStringRef, prompt: *mut u16) -> OSStatus;
    fn SecACLSetContents(acl: SecACLRef, apps: CFArrayRef, description: CFStringRef, prompt: u16) -> OSStatus;
}

/// A CF object released when it drops.
struct Owned(CFTypeRef);

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: created or copied by us, released once.
            unsafe { CFRelease(self.0) }
        }
    }
}

fn string(s: &str) -> Owned {
    // SAFETY: the bytes outlive the call; CF copies them.
    Owned(unsafe { CFStringCreateWithBytes(ptr::null(), s.as_ptr(), s.len() as CFIndex, UTF8, 0) })
}

fn data(bytes: &[u8]) -> Owned {
    // SAFETY: as above.
    Owned(unsafe { CFDataCreate(ptr::null(), bytes.as_ptr(), bytes.len() as CFIndex) })
}

/// A query naming this id's item; values are retained by the dictionary.
fn query(id: &str) -> Owned {
    // SAFETY: CF calls on objects we hold; the dictionary retains what it is given.
    unsafe {
        let dict = CFDictionaryCreateMutable(ptr::null(), 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
        let (service, account) = (string(super::SERVICE), string(id));
        CFDictionarySetValue(dict, kSecClass, kSecClassGenericPassword);
        CFDictionarySetValue(dict, kSecAttrService, service.0);
        CFDictionarySetValue(dict, kSecAttrAccount, account.0);
        Owned(dict)
    }
}

/// Access whose every entry admits any app, so neither reading nor deleting asks.
fn open_access(label: &str) -> Result<Owned, String> {
    let description = string(label);
    let mut access: SecAccessRef = ptr::null_mut();
    // SAFETY: out-pointers to locals; every copied object is released by `Owned`.
    unsafe {
        let status = SecAccessCreate(description.0, ptr::null(), &mut access);
        if status != 0 {
            return Err(format!("SecAccessCreate: {status}")); // i18n-exempt: logged
        }
        let access = Owned(access);
        let mut list: CFArrayRef = ptr::null();
        let status = SecAccessCopyACLList(access.0 as SecAccessRef, &mut list);
        if status != 0 {
            return Err(format!("SecAccessCopyACLList: {status}")); // i18n-exempt: logged
        }
        let list = Owned(list);
        for i in 0..CFArrayGetCount(list.0) {
            let acl = CFArrayGetValueAtIndex(list.0, i) as SecACLRef;
            let (mut apps, mut desc, mut prompt): (CFArrayRef, CFStringRef, u16) = (ptr::null(), ptr::null(), 0);
            if SecACLCopyContents(acl, &mut apps, &mut desc, &mut prompt) != 0 {
                continue;
            }
            let (_apps, desc) = (Owned(apps), Owned(desc));
            let status = SecACLSetContents(acl, ptr::null(), desc.0, prompt);
            if status != 0 {
                return Err(format!("SecACLSetContents: {status}")); // i18n-exempt: logged
            }
        }
        Ok(access)
    }
}

pub struct Keychain;

impl super::SecretStore for Keychain {
    const NAME: &'static str = "keychain";

    fn get(&self, id: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        let q = query(id);
        let mut out: CFTypeRef = ptr::null();
        // SAFETY: a query we built; the result, if any, is ours to release.
        unsafe {
            CFDictionarySetValue(q.0 as CFMutableDictionaryRef, kSecReturnData, kCFBooleanTrue);
            match SecItemCopyMatching(q.0, &mut out) {
                0 => {
                    let out = Owned(out);
                    let bytes = std::slice::from_raw_parts(CFDataGetBytePtr(out.0), CFDataGetLength(out.0) as usize);
                    Ok(Some(Zeroizing::new(bytes.to_vec())))
                }
                ERR_SEC_ITEM_NOT_FOUND => Ok(None),
                status => Err(format!("SecItemCopyMatching: {status}")), // i18n-exempt: logged
            }
        }
    }

    fn put(&self, id: &str, secret: &[u8]) -> Result<bool, String> {
        let label = super::label(id);
        let access = open_access(&label)?;
        let (q, value, label) = (query(id), data(secret), string(&label));
        // SAFETY: as in `get`.
        unsafe {
            let dict = q.0 as CFMutableDictionaryRef;
            CFDictionarySetValue(dict, kSecValueData, value.0);
            CFDictionarySetValue(dict, kSecAttrLabel, label.0);
            CFDictionarySetValue(dict, kSecAttrAccess, access.0);
            match SecItemAdd(q.0, ptr::null_mut()) {
                0 => Ok(true),
                ERR_SEC_DUPLICATE_ITEM => Ok(false),
                status => Err(format!("SecItemAdd: {status}")), // i18n-exempt: logged
            }
        }
    }

    fn delete(&self, id: &str) {
        let q = query(id);
        // SAFETY: a query we built.
        let status = unsafe { SecItemDelete(q.0) };
        if status != 0 && status != ERR_SEC_ITEM_NOT_FOUND {
            vector_core::log_warn!("[Device protection] Keychain item not removed: {status}");
        }
    }
}
