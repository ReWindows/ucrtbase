//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const std::exception::`vftable'", rva: 0xC4BD0, first_slot: 0, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_exception::`vftable'", rva: 0xC4BE8, first_slot: 2, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_cast::`vftable'", rva: 0xC4C00, first_slot: 4, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_typeid::`vftable'", rva: 0xC4C18, first_slot: 6, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::__non_rtti_object::`vftable'", rva: 0xC4C30, first_slot: 8, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const charNode::`vftable'", rva: 0xC5358, first_slot: 11, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const pcharNode::`vftable'", rva: 0xC5380, first_slot: 15, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const pDNameNode::`vftable'", rva: 0xC53A8, first_slot: 19, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const DNameStatusNode::`vftable'", rva: 0xC53D0, first_slot: 23, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const pairNode::`vftable'", rva: 0xC53F8, first_slot: 27, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0xC5490, first_slot: 31, slot_count: 1, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0xC4BD0, slot: 0, byte_offset: 0, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC4BD0, slot: 1, byte_offset: 8, target_rva: 0x47E10, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC4BE8, slot: 0, byte_offset: 0, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC4BE8, slot: 1, byte_offset: 8, target_rva: 0x47E10, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C00, slot: 0, byte_offset: 0, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C00, slot: 1, byte_offset: 8, target_rva: 0x47E10, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C18, slot: 0, byte_offset: 0, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C18, slot: 1, byte_offset: 8, target_rva: 0x47E10, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C30, slot: 0, byte_offset: 0, target_rva: 0x46DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C30, slot: 1, byte_offset: 8, target_rva: 0x47E10, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC4C30, slot: 2, byte_offset: 16, target_rva: 0x552C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xC5358, slot: 0, byte_offset: 0, target_rva: 0x508A0, target_id: Some("?length@charNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl charNode::length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5358, slot: 1, byte_offset: 8, target_rva: 0x50AA0, target_id: Some("?raw_length@charNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl charNode::raw_length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5358, slot: 2, byte_offset: 16, target_rva: 0x4D2D0, target_id: Some("?getLastChar@charNode@@UEBADXZ"), target_name: Some("public: virtual char __cdecl charNode::getLastChar(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5358, slot: 3, byte_offset: 24, target_rva: 0x4EE60, target_id: Some("?getString@charNode@@UEBAPEADPEAD0@Z"), target_name: Some("public: virtual char * __cdecl charNode::getString(char *, char *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5380, slot: 0, byte_offset: 0, target_rva: 0x50960, target_id: Some("?length@pcharNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pcharNode::length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5380, slot: 1, byte_offset: 8, target_rva: 0x50AD0, target_id: Some("?raw_length@pcharNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pcharNode::raw_length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5380, slot: 2, byte_offset: 16, target_rva: 0x4D380, target_id: Some("?getLastChar@pcharNode@@UEBADXZ"), target_name: Some("public: virtual char __cdecl pcharNode::getLastChar(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5380, slot: 3, byte_offset: 24, target_rva: 0x4EF30, target_id: Some("?getString@pcharNode@@UEBAPEADPEAD0@Z"), target_name: Some("public: virtual char * __cdecl pcharNode::getString(char *, char *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53A8, slot: 0, byte_offset: 0, target_rva: 0x508B0, target_id: Some("?length@pDNameNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pDNameNode::length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53A8, slot: 1, byte_offset: 8, target_rva: 0x50AB0, target_id: Some("?raw_length@pDNameNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pDNameNode::raw_length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53A8, slot: 2, byte_offset: 16, target_rva: 0x4D2E0, target_id: Some("?getLastChar@pDNameNode@@UEBADXZ"), target_name: Some("public: virtual char __cdecl pDNameNode::getLastChar(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53A8, slot: 3, byte_offset: 24, target_rva: 0x4EE80, target_id: Some("?getString@pDNameNode@@UEBAPEADPEAD0@Z"), target_name: Some("public: virtual char * __cdecl pDNameNode::getString(char *, char *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53D0, slot: 0, byte_offset: 0, target_rva: 0x50890, target_id: Some("?length@DNameStatusNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl DNameStatusNode::length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53D0, slot: 1, byte_offset: 8, target_rva: 0x50A90, target_id: Some("?raw_length@DNameStatusNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl DNameStatusNode::raw_length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53D0, slot: 2, byte_offset: 16, target_rva: 0x4D2B0, target_id: Some("?getLastChar@DNameStatusNode@@UEBADXZ"), target_name: Some("public: virtual char __cdecl DNameStatusNode::getLastChar(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53D0, slot: 3, byte_offset: 24, target_rva: 0x4EE10, target_id: Some("?getString@DNameStatusNode@@UEBAPEADPEAD0@Z"), target_name: Some("public: virtual char * __cdecl DNameStatusNode::getString(char *, char *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53F8, slot: 0, byte_offset: 0, target_rva: 0x508F0, target_id: Some("?length@pairNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pairNode::length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53F8, slot: 1, byte_offset: 8, target_rva: 0x50AC0, target_id: Some("?raw_length@pairNode@@UEBAHXZ"), target_name: Some("public: virtual int __cdecl pairNode::raw_length(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53F8, slot: 2, byte_offset: 16, target_rva: 0x4D320, target_id: Some("?getLastChar@pairNode@@UEBADXZ"), target_name: Some("public: virtual char __cdecl pairNode::getLastChar(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC53F8, slot: 3, byte_offset: 24, target_rva: 0x4EEC0, target_id: Some("?getString@pairNode@@UEBAPEADPEAD0@Z"), target_name: Some("public: virtual char * __cdecl pairNode::getString(char *, char *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xC5490, slot: 0, byte_offset: 0, target_rva: 0x53080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
];

/// Reads a raw function pointer from an object's primary vftable.
///
/// # Safety
/// `object` must point to a live object with a readable primary vftable,
/// and `slot` must be valid for that concrete object. This function does
/// not invent or transmute a callable signature.
pub unsafe fn raw_object_slot(object: *const c_void, slot: usize) -> Option<*const ()> {
if object.is_null() { return None; }
let table = unsafe { *(object.cast::<*const *const ()>()) };
if table.is_null() { return None; }
let target = unsafe { *table.add(slot) };
(!target.is_null()).then_some(target)
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__exception_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__exception_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_exception_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_exception_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_cast_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_cast_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_typeid_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_typeid_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std____non_rtti_object_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std____non_rtti_object_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual int __cdecl charNode::length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn charNode_vslot_0_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual int __cdecl charNode::raw_length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn charNode_vslot_1_raw_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual char __cdecl charNode::getLastChar(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn charNode_vslot_2_getLastChar(this: *const c_void) -> i8 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i8 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual char * __cdecl charNode::getString(char *, char *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn charNode_vslot_3_getString(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual int __cdecl pcharNode::length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pcharNode_vslot_0_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual int __cdecl pcharNode::raw_length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pcharNode_vslot_1_raw_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual char __cdecl pcharNode::getLastChar(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pcharNode_vslot_2_getLastChar(this: *const c_void) -> i8 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i8 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual char * __cdecl pcharNode::getString(char *, char *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pcharNode_vslot_3_getString(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual int __cdecl pDNameNode::length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pDNameNode_vslot_0_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual int __cdecl pDNameNode::raw_length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pDNameNode_vslot_1_raw_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual char __cdecl pDNameNode::getLastChar(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pDNameNode_vslot_2_getLastChar(this: *const c_void) -> i8 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i8 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual char * __cdecl pDNameNode::getString(char *, char *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pDNameNode_vslot_3_getString(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual int __cdecl DNameStatusNode::length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DNameStatusNode_vslot_0_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual int __cdecl DNameStatusNode::raw_length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DNameStatusNode_vslot_1_raw_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual char __cdecl DNameStatusNode::getLastChar(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DNameStatusNode_vslot_2_getLastChar(this: *const c_void) -> i8 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i8 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual char * __cdecl DNameStatusNode::getString(char *, char *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DNameStatusNode_vslot_3_getString(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual int __cdecl pairNode::length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pairNode_vslot_0_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual int __cdecl pairNode::raw_length(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pairNode_vslot_1_raw_length(this: *const c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual char __cdecl pairNode::getLastChar(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pairNode_vslot_2_getLastChar(this: *const c_void) -> i8 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> i8 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual char * __cdecl pairNode::getString(char *, char *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn pairNode_vslot_3_getString(this: *const c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn type_info_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}
