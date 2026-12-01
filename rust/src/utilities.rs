//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1028);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x11e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x1fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x2014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_____double__double____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x20b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x2118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x2118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x21e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const____wchar_t_______wchar_t____wchar_t_const____wchar_t______wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x24cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> f32 {
    let address = crate::resolve(0x28a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> f64 {
    let address = crate::resolve(0x28a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const_____char_const____char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x29d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__char_const_____int__char_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x32f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___unsigned_short_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____double__int__char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 {
    let address = crate::resolve(0x57cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x580c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x580c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x5834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () {
    let address = crate::resolve(0x5864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x5864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_string_input_adapter_char_get(this: *mut crt_stdio_input_string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x5880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_string_input_adapter_char_unget(this: *mut crt_stdio_input_string_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x58a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x5994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x5a18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_literal_character(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x5a74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x5ad8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x5bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x5c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_advance(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x5d14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x78d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_9bd929c17696992ce54f1d748594fc62>@@AEAV<lambda_082c17da81b0962e08c0587ee0fac50c>@@V<lambda_9c08ac857f4975304d44e9f601d9b878>@@@?$__crt_seh_guarded_call@PEAD@@QEAAPEAD$$QEAV<lambda_9bd929c17696992ce54f1d748594fc62>@@AEAV<lambda_082c17da81b0962e08c0587ee0fac50c>@@$$QEAV<lambda_9c08ac857f4975304d44e9f601d9b878>@@@Z
pub unsafe fn crt_seh_guarded_call_char_operator___class__lambda_9bd929c17696992ce54f1d748594fc62___class__lambda_082c17da81b0962e08c0587ee0fac50c_____class__lambda_9c08ac857f4975304d44e9f601d9b878(this: *mut crt_seh_guarded_call_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7bfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_get(this: *mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x8788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x87b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x8904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x89a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset() -> () {
    let address = crate::resolve(0x9104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?is_os_call@__crt_state_management@@YA_NXZ
pub unsafe fn crt_state_management_is_os_call(this: *mut crt_state_management) -> bool {
    let address = crate::resolve(0x91a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9fbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xa210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0xa884);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0xa8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0xa960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_LocaleUpdate@@QEAA@QEAU__crt_locale_pointers@@@Z
pub unsafe fn LocaleUpdate_LocaleUpdate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xaab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_LocaleUpdate@@QEAA@XZ
pub unsafe fn LocaleUpdate_LocaleUpdate_2(this: *mut LocaleUpdate) -> () {
    let address = crate::resolve(0xac50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LocaleUpdate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___unsigned_short__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0xb578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0xb614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xc480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xc6bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xc6bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xc830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xc940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> i32 {
    let address = crate::resolve(0xcfe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float___float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> f32 {
    let address = crate::resolve(0xd070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double___double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> f64 {
    let address = crate::resolve(0xd070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xd0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____int____cdecl____void____struct__onexit_table_t____int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_7777bce6b2f8c936911f934f8298dc43>@@AEAV<lambda_f03950bc5685219e0bcd2087efbe011e>@@V<lambda_3883c3dff614d5e0c5f61bb1ac94921c>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_7777bce6b2f8c936911f934f8298dc43>@@AEAV<lambda_f03950bc5685219e0bcd2087efbe011e>@@$$QEAV<lambda_3883c3dff614d5e0c5f61bb1ac94921c>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_7777bce6b2f8c936911f934f8298dc43___class__lambda_f03950bc5685219e0bcd2087efbe011e_____class__lambda_3883c3dff614d5e0c5f61bb1ac94921c(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_c376a267cfb53b6959b3b692ec76b120>@@AEAV<lambda_9a32fed5bf61b6b509b2d3f6003082a1>@@V<lambda_572fbb9fa0ab338edf41edfd4b5fcc8d>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_c376a267cfb53b6959b3b692ec76b120>@@AEAV<lambda_9a32fed5bf61b6b509b2d3f6003082a1>@@$$QEAV<lambda_572fbb9fa0ab338edf41edfd4b5fcc8d>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_c376a267cfb53b6959b3b692ec76b120___class__lambda_9a32fed5bf61b6b509b2d3f6003082a1_____class__lambda_572fbb9fa0ab338edf41edfd4b5fcc8d(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_638799b9deba96c50f710eeac98168cd>@@AEAV<lambda_22ebabd17bc4fa466a2aca6d8deb888d>@@V<lambda_a6f7d7db0129f75315ebf26d50c089f1>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_638799b9deba96c50f710eeac98168cd>@@AEAV<lambda_22ebabd17bc4fa466a2aca6d8deb888d>@@$$QEAV<lambda_a6f7d7db0129f75315ebf26d50c089f1>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_638799b9deba96c50f710eeac98168cd___class__lambda_22ebabd17bc4fa466a2aca6d8deb888d_____class__lambda_a6f7d7db0129f75315ebf26d50c089f1(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_751a882b2c74d4b022dec766aa51a29a>@@AEAV<lambda_628dfdc04ba53c8bfc02c9951375f3f5>@@V<lambda_f6c7be5f7998530c34de24c7437d6b54>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_751a882b2c74d4b022dec766aa51a29a>@@AEAV<lambda_628dfdc04ba53c8bfc02c9951375f3f5>@@$$QEAV<lambda_f6c7be5f7998530c34de24c7437d6b54>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_751a882b2c74d4b022dec766aa51a29a___class__lambda_628dfdc04ba53c8bfc02c9951375f3f5_____class__lambda_f6c7be5f7998530c34de24c7437d6b54(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_638071c8ff4a7adc38ebf97819af8252>@@AEAV<lambda_c24b6d9e7c4576f9a5efdbd124f9441f>@@V<lambda_b22ff52eb36be97581a67924712ed724>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_638071c8ff4a7adc38ebf97819af8252>@@AEAV<lambda_c24b6d9e7c4576f9a5efdbd124f9441f>@@$$QEAV<lambda_b22ff52eb36be97581a67924712ed724>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_638071c8ff4a7adc38ebf97819af8252___class__lambda_c24b6d9e7c4576f9a5efdbd124f9441f_____class__lambda_b22ff52eb36be97581a67924712ed724(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xd830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xdbb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?leave_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_leave_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0xdcf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?enter_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_enter_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0xdd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_0ae27a3a962d80f24befdcbee591983d>@@AEAV<lambda_8d0ee55de4b1038c4002e0adecdf1839>@@V<lambda_dc504788e8f1664fe9b84e20bfb512f2>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_0ae27a3a962d80f24befdcbee591983d>@@AEAV<lambda_8d0ee55de4b1038c4002e0adecdf1839>@@$$QEAV<lambda_dc504788e8f1664fe9b84e20bfb512f2>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_0ae27a3a962d80f24befdcbee591983d___class__lambda_8d0ee55de4b1038c4002e0adecdf1839_____class__lambda_dc504788e8f1664fe9b84e20bfb512f2(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_886d6c58226a84441f68b9f2b8217b83>@@AEAV<lambda_ab61a845afdef5b7c387490eaf3616ee>@@V<lambda_f7f22ab5edc0698d5f6905b0d3f44752>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_886d6c58226a84441f68b9f2b8217b83>@@AEAV<lambda_ab61a845afdef5b7c387490eaf3616ee>@@$$QEAV<lambda_f7f22ab5edc0698d5f6905b0d3f44752>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_886d6c58226a84441f68b9f2b8217b83___class__lambda_ab61a845afdef5b7c387490eaf3616ee_____class__lambda_f7f22ab5edc0698d5f6905b0d3f44752(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_123965863b7b46a3332720573f9ce793>@@AEAV<lambda_ad52fe89635f51ec3b38e9c3ac6dac81>@@V<lambda_8d528b66de6ae1e796d7f5e3101fca72>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_123965863b7b46a3332720573f9ce793>@@AEAV<lambda_ad52fe89635f51ec3b38e9c3ac6dac81>@@$$QEAV<lambda_8d528b66de6ae1e796d7f5e3101fca72>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_123965863b7b46a3332720573f9ce793___class__lambda_ad52fe89635f51ec3b38e9c3ac6dac81_____class__lambda_8d528b66de6ae1e796d7f5e3101fca72(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_d8a01803c7231904df012bb083be9e3a>@@AEAV<lambda_b163b37eafe0a13f2c371fafeb0365c9>@@AEAV<lambda_8dff2cf36a5417162780cd64fa2883ef>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_d8a01803c7231904df012bb083be9e3a>@@AEAV<lambda_b163b37eafe0a13f2c371fafeb0365c9>@@AEAV<lambda_8dff2cf36a5417162780cd64fa2883ef>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_d8a01803c7231904df012bb083be9e3a___class__lambda_b163b37eafe0a13f2c371fafeb0365c9_____class__lambda_8dff2cf36a5417162780cd64fa2883ef(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe7dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_9529fede68560d7205a1271ab16b352e>@@AEAV<lambda_ebf8c556deb379764da826e7bb46e993>@@V<lambda_db92443d3c9ace7c8a20b950bb983b5a>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_9529fede68560d7205a1271ab16b352e>@@AEAV<lambda_ebf8c556deb379764da826e7bb46e993>@@$$QEAV<lambda_db92443d3c9ace7c8a20b950bb983b5a>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_9529fede68560d7205a1271ab16b352e___class__lambda_ebf8c556deb379764da826e7bb46e993_____class__lambda_db92443d3c9ace7c8a20b950bb983b5a(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe80c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_410d79af7f07d98d83a3f525b3859a53>@@AEAV<lambda_3e16ef9562a7dcce91392c22ab16ea36>@@V<lambda_38119f0e861e05405d8a144b9b982f0a>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_410d79af7f07d98d83a3f525b3859a53>@@AEAV<lambda_3e16ef9562a7dcce91392c22ab16ea36>@@$$QEAV<lambda_38119f0e861e05405d8a144b9b982f0a>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_410d79af7f07d98d83a3f525b3859a53___class__lambda_3e16ef9562a7dcce91392c22ab16ea36_____class__lambda_38119f0e861e05405d8a144b9b982f0a(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_efdfa57d1f175319df784efa44bb7b81>@@AEAV<lambda_5f0a4c1567f8adc6734073e5d1e1b35c>@@V<lambda_2e8a7d3640ea6ccb4c2413664c2db6fd>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_efdfa57d1f175319df784efa44bb7b81>@@AEAV<lambda_5f0a4c1567f8adc6734073e5d1e1b35c>@@$$QEAV<lambda_2e8a7d3640ea6ccb4c2413664c2db6fd>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_efdfa57d1f175319df784efa44bb7b81___class__lambda_5f0a4c1567f8adc6734073e5d1e1b35c_____class__lambda_2e8a7d3640ea6ccb4c2413664c2db6fd(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe90c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_2d41944a1d46af3157314b8a01080d33>@@AEAV<lambda_8f455de75cd7d7f24b4096f044d8b9e6>@@V<lambda_aa500f224e6afead328df44964fe2772>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_2d41944a1d46af3157314b8a01080d33>@@AEAV<lambda_8f455de75cd7d7f24b4096f044d8b9e6>@@$$QEAV<lambda_aa500f224e6afead328df44964fe2772>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_2d41944a1d46af3157314b8a01080d33___class__lambda_8f455de75cd7d7f24b4096f044d8b9e6_____class__lambda_aa500f224e6afead328df44964fe2772(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xe970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_f2e299630e499de9f9a165e60fcd3db5>@@AEAV<lambda_2ae9d31cdba2644fcbeaf08da7c24588>@@V<lambda_40d01ff24d0e7b3814fdbdcee8eab3c7>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_f2e299630e499de9f9a165e60fcd3db5>@@AEAV<lambda_2ae9d31cdba2644fcbeaf08da7c24588>@@$$QEAV<lambda_40d01ff24d0e7b3814fdbdcee8eab3c7>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_f2e299630e499de9f9a165e60fcd3db5___class__lambda_2ae9d31cdba2644fcbeaf08da7c24588_____class__lambda_40d01ff24d0e7b3814fdbdcee8eab3c7(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xea28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_aa87e3671a710a21b5dc78c0bdf72e11>@@AEAV<lambda_92619d2358a28f41a33ba319515a20b9>@@V<lambda_6992ecaafeb10aed2b74cb1fae11a551>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_aa87e3671a710a21b5dc78c0bdf72e11>@@AEAV<lambda_92619d2358a28f41a33ba319515a20b9>@@$$QEAV<lambda_6992ecaafeb10aed2b74cb1fae11a551>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_aa87e3671a710a21b5dc78c0bdf72e11___class__lambda_92619d2358a28f41a33ba319515a20b9_____class__lambda_6992ecaafeb10aed2b74cb1fae11a551(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xeab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t_____struct__onexit_table_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xec98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0xf11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xf168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xf280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xf478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xf570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xf9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@U__acrt_ptd@@U__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy_crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x11110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@U__crt_lc_time_data@@U__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy_crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x11110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@_WU__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy_crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x11110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?release@?$__crt_unique_heap_ptr@DU__crt_internal_free_policy@@@@QEAAXXZ
pub unsafe fn crt_unique_heap_ptr_char__struct___crt_internal_free_policy_release(this: *mut crt_unique_heap_ptr_char__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x11110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_char__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x111b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node_____struct___type_info_node____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x11478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x114d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ
pub unsafe fn crt_stdio_output_formatting_buffer_scratch_data_char(this: *mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char_ctor_class___crt_stdio_output__stream_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x11ee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char_ctor_class___crt_stdio_output__string_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x11ee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?initialize@?$dual_state_global@J@__crt_state_management@@QEAAXJ@Z
pub unsafe fn crt_state_management_dual_state_global_long_initialize(this: *mut crt_state_management_dual_state_global_long, p0: i32) -> () {
    let address = crate::resolve(0x12908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management_dual_state_global_long, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_c_string_character_source_wchar_t_unget(this: *mut crt_strtox_c_string_character_source_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x130b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x130d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x142ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x14370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x1449c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x14644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x1471c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x147f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x149f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x14ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x14d0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x14e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x14f14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x15068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x150d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x1519c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x153bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_character(this: *const crt_stdio_output_string_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x15654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, i8, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_string(this: *const crt_stdio_output_string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x156a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x157a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@__crt_deferred_errno_cache@@QEAAAEAHXZ
pub unsafe fn crt_deferred_errno_cache_get(this: *mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x16538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$c_string_character_source@D@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_c_string_character_source_char_validate(this: *const crt_strtox_c_string_character_source_char) -> bool {
    let address = crate::resolve(0x177dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_c_string_character_source_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_c_string_character_source_char_unget(this: *mut crt_strtox_c_string_character_source_char, p0: i8) -> () {
    let address = crate::resolve(0x17808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1__crt_errno_guard@@QEAA@XZ
pub unsafe fn crt_errno_guard_crt_errno_guard(this: *mut crt_errno_guard) -> () {
    let address = crate::resolve(0x1783c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_errno_guard) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z
pub unsafe fn acrt_stdio_parse_mode_plus(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x17858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int___unsigned_int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x18930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x18ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x18b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____int___char_const____char_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int______cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____int64_t_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@H@@YA_NH@Z
pub unsafe fn crt_time_is_leap_year_int(p0: i32) -> bool {
    let address = crate::resolve(0x1ba88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@J@@YA_NJ@Z
pub unsafe fn crt_time_is_leap_year_long(p0: i32) -> bool {
    let address = crate::resolve(0x1ba88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_elapsed_leap_years@H@@YAHH@Z
pub unsafe fn crt_time_elapsed_leap_years_int(p0: i32) -> i32 {
    let address = crate::resolve(0x1bae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const_____char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ec20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x1f3d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char________char________int_______struct__iobuf____char________char________int______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____void____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x1f854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_crop_zeroes(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1fd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ff30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_const____struct___std_exception_data_____struct___std_exception_data_const____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20004);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____double___double__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x20a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x20cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int___char_const____char______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x20e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x20f38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z
pub unsafe fn crt_stdio_input_scanset_buffer_wchar_t_test(this: *const crt_stdio_input_scanset_buffer_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x21088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_buffer_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ
pub unsafe fn crt_stdio_input_scanset_storage_2_data(this: *const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x210d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___int__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x213ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____int___int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x21484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_GetEstablisherFrame@@YAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z
pub unsafe fn GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38918);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_GetRangeOfTrysToCheck@@YAPEBU_s_TryBlockMapEntry@@PEA_KPEBU_s_FuncInfo@@HHPEAI2PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn GetRangeOfTrysToCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x389ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__FrameUnwindToEmptyState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__SehTransFilter@@YAHPEAU_EXCEPTION_POINTERS@@PEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@PEAH@Z
pub unsafe fn SehTransFilter(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38bb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction0@@YAXPEAXP6AX0@Z@Z
pub unsafe fn CallMemberFunction0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction1@@YAXPEAXP6AX0@Z0@Z
pub unsafe fn CallMemberFunction1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39b48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction2@@YAXPEAXP6AX0@Z0H@Z
pub unsafe fn CallMemberFunction2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x39b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEAPEBDD@Z
pub unsafe fn DName_DName(p0: *mut ::core::ffi::c_void, p1: i8) -> () {
    let address = crate::resolve(0x3bab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEBV0@@Z
pub unsafe fn DName_DName_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3bb98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@D@Z
pub unsafe fn DName_DName_3(p0: i8) -> () {
    let address = crate::resolve(0x3bbac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEAV0@@Z
pub unsafe fn DName_DName_4(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3bbec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEBD@Z
pub unsafe fn DName_DName_5(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3bc78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0UnDecorator@@QEAA@PEADPEBDHP6APEADJ@ZK@Z
pub unsafe fn UnDecorator_UnDecorator(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: u32) -> () {
    let address = crate::resolve(0x3be68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0pcharNode@@QEAA@PEBDH@Z
pub unsafe fn pcharNode_pcharNode(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3bee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??4DName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3bf70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??BUnDecorator@@QEAAPEADXZ
pub unsafe fn UnDecorator_operator_char(this: *mut UnDecorator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UnDecorator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@AEBV0@@Z
pub unsafe fn DName_operator_2(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@D@Z
pub unsafe fn DName_operator_3(this: *mut DName, p0: i8) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, i8) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator_4(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z
pub unsafe fn Replicator_operator(this: *mut Replicator, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Replicator, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@DName@@AEAAXPEAVDNameNode@@@Z
pub unsafe fn DName_append(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?doPchar@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3d1d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@DNameStatusNode@@UEBADXZ
pub unsafe fn DNameStatusNode_getLastChar(this: *const DNameStatusNode) -> i8 {
    let address = crate::resolve(0x3f380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@charNode@@UEBADXZ
pub unsafe fn charNode_getLastChar(this: *const charNode) -> i8 {
    let address = crate::resolve(0x3f3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pDNameNode@@UEBADXZ
pub unsafe fn pDNameNode_getLastChar(this: *const pDNameNode) -> i8 {
    let address = crate::resolve(0x3f3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pairNode@@UEBADXZ
pub unsafe fn pairNode_getLastChar(this: *const pairNode) -> i8 {
    let address = crate::resolve(0x3f3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pcharNode@@UEBADXZ
pub unsafe fn pcharNode_getLastChar(this: *const pcharNode) -> i8 {
    let address = crate::resolve(0x3f420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getNumberOfDimensions@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getNumberOfDimensions() -> i32 {
    let address = crate::resolve(0x3f500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DName@@QEBAPEADPEADH@Z
pub unsafe fn DName_getString(this: *const DName, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DName, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z
pub unsafe fn DNameStatusNode_getString(this: *const DNameStatusNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x408b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@charNode@@UEBAPEADPEAD0@Z
pub unsafe fn charNode_getString(this: *const charNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pDNameNode@@UEBAPEADPEAD0@Z
pub unsafe fn pDNameNode_getString(this: *const pDNameNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pairNode@@UEBAPEADPEAD0@Z
pub unsafe fn pairNode_getString(this: *const pairNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pcharNode@@UEBAPEADPEAD0@Z
pub unsafe fn pcharNode_getString(this: *const pcharNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x409c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getTypeEncoding@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getTypeEncoding() -> i32 {
    let address = crate::resolve(0x41424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?length@DNameStatusNode@@UEBAHXZ
pub unsafe fn DNameStatusNode_length(this: *const DNameStatusNode) -> i32 {
    let address = crate::resolve(0x41d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@charNode@@UEBAHXZ
pub unsafe fn charNode_length(this: *const charNode) -> i32 {
    let address = crate::resolve(0x41d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pDNameNode@@UEBAHXZ
pub unsafe fn pDNameNode_length(this: *const pDNameNode) -> i32 {
    let address = crate::resolve(0x41da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pairNode@@UEBAHXZ
pub unsafe fn pairNode_length(this: *const pairNode) -> i32 {
    let address = crate::resolve(0x41dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pcharNode@@UEBAHXZ
pub unsafe fn pcharNode_length(this: *const pcharNode) -> i32 {
    let address = crate::resolve(0x41e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__GetCurrentState@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn GetCurrentState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x432f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__GetUnwindTryBlock@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn GetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__SetState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn SetState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x43354);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__SetUnwindTryBlock@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn SetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x43368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__StateFromControlPc@@YAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x433ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43d74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x43d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x43d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset_2(this: *mut crt_state_management_scoped_global_state_reset) -> () {
    let address = crate::resolve(0x4dd3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management_scoped_global_state_reset) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x4dd58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_validate(this: *const crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x4dfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_advance(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x4dfe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_ctor_class___crt_stdio_output__stream_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e16c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_ctor_class___crt_stdio_output__string_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e16c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e1f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float___float__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i16 {
    let address = crate::resolve(0x4e2a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double___double__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i16 {
    let address = crate::resolve(0x4e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____double_____short____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x4e33c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____long_double_____short____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x4e390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x4e3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x4e428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x4e47c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____float__long___float____float__long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: f32, p3: i32) -> i16 {
    let address = crate::resolve(0x4e4cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, f32, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x4e530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x4e574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x4e5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x4e618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____short___long_double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x4e65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____long___long_double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x4e6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct___crt_locale_pointers_____unsigned_short__struct___crt_locale_pointers____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x4e764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct__iobuf_____unsigned_short__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x4e764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__iobuf_____wchar_t__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x4e764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> u16 {
    let address = crate::resolve(0x4e7c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf_____struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x4e808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x4e85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x4e8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32) -> i32 {
    let address = crate::resolve(0x4e8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct___crt_locale_pointers_____unsigned_char__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short___unsigned_short__unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> i32 {
    let address = crate::resolve(0x4e9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short__struct___crt_locale_pointers_____unsigned_short__unsigned_short__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ea08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x4ea68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x4eac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_locale_pointers_____int__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eb24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x4eb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ebcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32____int__struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64____int__struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ecbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____int__struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____int__struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4edac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___int__void____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4edfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_int___int__void_const____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x4eec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4f038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_pointers_____int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCEPTION_POINTERS_____unsigned_long__struct__EXCEPTION_POINTERS____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4f0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float___float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x4f13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double___double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x4f13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____float___float__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x4f13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> i32 {
    let address = crate::resolve(0x4f190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> i32 {
    let address = crate::resolve(0x4f238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x4f5e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___crt_locale_pointers_____char____wchar_t__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int___int____unsigned_int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> i32 {
    let address = crate::resolve(0x4f92c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__int__int___int____char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x4fa64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int__int__int___int____wchar_t_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x4fad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_int__unsigned_int___unsigned_int____unsigned_int__unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> i32 {
    let address = crate::resolve(0x4fb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fb9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fbdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char_const_____char______uint64_t____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fc1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fc7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const_____struct__iobuf______char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fcbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const____struct__iobuf_____struct__iobuf______char_const____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fd1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const_____struct__iobuf______wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf_____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fe44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wchar_t_const_____wchar_t______uint64_t____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fe84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____struct__LDOUBLE____char____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50044);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char____struct___crt_locale_pointers_____struct__LDOUBLE____char____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x500f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int___struct__iobuf____long__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x50174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_____struct__iobuf____int64_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5024c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_const_____struct__iobuf____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5029c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int___struct__timespec32___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x50360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int___struct__timespec64___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x503b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____struct_tm____long_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const_____struct_tm____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____struct___crt_locale_pointers_____char_const____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x50d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wchar_t_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x50d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int___char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32) -> i32 {
    let address = crate::resolve(0x50ddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int__int____int___char_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x50e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf32____char_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf64____char_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32____char_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x510a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32i64____char_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x510f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64____char_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64i32____char_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int__int__int____int___wchar_t_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x514e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf32____wchar_t_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x515a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf64____wchar_t_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x515f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__iobuf_____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32____wchar_t_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32i64____wchar_t_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x516e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64____wchar_t_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64i32____wchar_t_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x517d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x517d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x517d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x51d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct__diskfree_t_____unsigned_int__struct__diskfree_t____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____struct_tm____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51de8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsigned_int___struct_tm____unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x51e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const_____unsigned_char_const____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51e78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x51f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int___int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x51f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x51f58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int___char_const____char______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x51fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x520b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5211c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x52180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x521e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___float__unsigned_int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: u32) -> f32 {
    let address = crate::resolve(0x52220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, u32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__float___float__float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: f32) -> f32 {
    let address = crate::resolve(0x52274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____float__float__int____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x522e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x523a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int___float__float_const____int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void, p3: i32) -> f32 {
    let address = crate::resolve(0x523f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5245c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char_______char_const____char______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x524a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x52504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x52570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x525cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: f64) -> f64 {
    let address = crate::resolve(0x526a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> f64 {
    let address = crate::resolve(0x52708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___double__unsigned_int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: u32) -> f64 {
    let address = crate::resolve(0x52760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, u32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__double___double__double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: f64) -> f64 {
    let address = crate::resolve(0x527b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_const____int___double__double_const____int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void, p3: i32) -> f64 {
    let address = crate::resolve(0x528d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x52bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x52bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x52bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x52bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__int_____double__double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______char_const____char______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x52df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int___int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x52fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____int___unsigned_long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int_____double__int__int____int____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x530e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5315c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iobuf_____char____int__struct__iobuf____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x531ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____char____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5320c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const____char_______char____char_const____char______char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____struct_tm_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5337c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int___unsigned_char____unsigned_int__unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int__struct___crt_locale_pointers_____unsigned_char____unsigned_int__struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x534d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x535b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char_______unsigned_char____unsigned_char_const____unsigned_char______unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x536d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_locale_pointers_____char____struct___crt_locale_pointers____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____struct___crt_locale_pointers_____unsigned_char____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___crt_locale_pointers_____wchar_t____struct___crt_locale_pointers____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53734);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const_____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x537dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x538e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_long______cdecl____void___long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x538e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x538e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char__________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x538e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x538e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__wchar_t_const_____int__wchar_t_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5392c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_____int__char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5397c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_const_____int__wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x539cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____struct__iobuf_____char_const____char_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53a1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____int___wchar_t_const____wchar_t_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____struct__iobuf_____wchar_t_const____wchar_t_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53ae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const_____int__wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int___long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar_t____int___unsigned_long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53ee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53f44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struct__iobuf_____wchar_t____int__struct__iobuf____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const_____wchar_t____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x53ff4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t___wchar_t____wchar_t__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x541b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____struct_tm_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x541fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int64_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type_info_data____struct___type_info_node_____struct___std_type_info_data____struct___type_info_node____char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5434c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int___unsigned_char_const____unsigned_int__unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x543a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int__struct___crt_locale_pointers_____unsigned_char_const____unsigned_int__struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x54478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x544c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char____char____int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x54500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_const____char_const____char_const_____char____char_const____char_const____char_const____char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5455c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x545c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointers_____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x546b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x546f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char_____struct__iobuf____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const_____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x547cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const____char_____char_const____char_const____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char____char____char_____char_const____char____char____char____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_const____wchar_t_____wchar_t_const____wchar_t_const____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5495c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t_____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5499c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54a08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_____unsigned_char____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x55c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_sopen@@YAHQEBDHHH@Z
pub unsafe fn sopen(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x55c94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_infinity(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_zero(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z
pub unsafe fn crt_strtox_assemble_floating_point_infinity_2(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z
pub unsafe fn crt_strtox_assemble_floating_point_zero_2(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e568);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?release@?$__crt_unique_heap_ptr@DU__crt_public_free_policy@@@@QEAAXXZ
pub unsafe fn crt_unique_heap_ptr_char__struct___crt_public_free_policy_release(this: *mut crt_unique_heap_ptr_char__struct___crt_public_free_policy) -> () {
    let address = crate::resolve(0x63828);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_char__struct___crt_public_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_3a04bfe258a31910a526c90b4d849d20>@@AEAV<lambda_1b3ad63c02abf531fe15530b52bade31>@@V<lambda_1755787d260f86bf828f8bf7552b2658>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_3a04bfe258a31910a526c90b4d849d20>@@AEAV<lambda_1b3ad63c02abf531fe15530b52bade31>@@$$QEAV<lambda_1755787d260f86bf828f8bf7552b2658>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_3a04bfe258a31910a526c90b4d849d20___class__lambda_1b3ad63c02abf531fe15530b52bade31_____class__lambda_1755787d260f86bf828f8bf7552b2658(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_96b0dce3ad2a93c5c9ed548730f377b6>@@AEAV<lambda_400f06e00cd32245fa85628833e911d2>@@V<lambda_da1c5379cfd7439e775ba9665cd8bf87>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_96b0dce3ad2a93c5c9ed548730f377b6>@@AEAV<lambda_400f06e00cd32245fa85628833e911d2>@@$$QEAV<lambda_da1c5379cfd7439e775ba9665cd8bf87>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_96b0dce3ad2a93c5c9ed548730f377b6___class__lambda_400f06e00cd32245fa85628833e911d2_____class__lambda_da1c5379cfd7439e775ba9665cd8bf87(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_a59c9183952f290e1f88b0789726fa45>@@AEAV<lambda_6fd52f3c2fb1c47a481b23175379f22a>@@V<lambda_4a930275767fc0415fefcffa3cf2c69f>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a59c9183952f290e1f88b0789726fa45>@@AEAV<lambda_6fd52f3c2fb1c47a481b23175379f22a>@@$$QEAV<lambda_4a930275767fc0415fefcffa3cf2c69f>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_a59c9183952f290e1f88b0789726fa45___class__lambda_6fd52f3c2fb1c47a481b23175379f22a_____class__lambda_4a930275767fc0415fefcffa3cf2c69f(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x646d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_d6a03b27cb314eb65d447ab85fffcbf2>@@AEAV<lambda_3e61fc1153d2eec3991e8733eecb5419>@@V<lambda_8d9723598c44aced2bc47669cc68e4e1>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d6a03b27cb314eb65d447ab85fffcbf2>@@AEAV<lambda_3e61fc1153d2eec3991e8733eecb5419>@@$$QEAV<lambda_8d9723598c44aced2bc47669cc68e4e1>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_d6a03b27cb314eb65d447ab85fffcbf2___class__lambda_3e61fc1153d2eec3991e8733eecb5419_____class__lambda_8d9723598c44aced2bc47669cc68e4e1(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6478c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_is_initialized@@YA_NXZ
pub unsafe fn acrt_stdio_is_initialized() -> bool {
    let address = crate::resolve(0x66f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> bool = ::core::mem::transmute(address);
    f()
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_bd00b5aa228bd7e7e5b2b5db5fd2933b>@@AEAV<lambda_777d11615145f89ee95b9466d285deeb>@@V<lambda_6e5e48fbd24f9f8f81b203eb3d877683>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_bd00b5aa228bd7e7e5b2b5db5fd2933b>@@AEAV<lambda_777d11615145f89ee95b9466d285deeb>@@$$QEAV<lambda_6e5e48fbd24f9f8f81b203eb3d877683>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_bd00b5aa228bd7e7e5b2b5db5fd2933b___class__lambda_777d11615145f89ee95b9466d285deeb_____class__lambda_6e5e48fbd24f9f8f81b203eb3d877683(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x670d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_0a55505eb881d180377eb1fc64ffb544>@@AEAV<lambda_862e9a3f04921db6ca1ce3faa2bf3edf>@@V<lambda_c91f0b5e4ab41df1063aa1a95f49bd71>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_0a55505eb881d180377eb1fc64ffb544>@@AEAV<lambda_862e9a3f04921db6ca1ce3faa2bf3edf>@@$$QEAV<lambda_c91f0b5e4ab41df1063aa1a95f49bd71>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_0a55505eb881d180377eb1fc64ffb544___class__lambda_862e9a3f04921db6ca1ce3faa2bf3edf_____class__lambda_c91f0b5e4ab41df1063aa1a95f49bd71(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x69340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_a48fd90c2dacdd6561e44078457d03a7>@@AEAV<lambda_ebab98244f73a74f49db879bf13fa982>@@V<lambda_8b3bdacfa7480f205f16cb49964db269>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_a48fd90c2dacdd6561e44078457d03a7>@@AEAV<lambda_ebab98244f73a74f49db879bf13fa982>@@$$QEAV<lambda_8b3bdacfa7480f205f16cb49964db269>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_a48fd90c2dacdd6561e44078457d03a7___class__lambda_ebab98244f73a74f49db879bf13fa982_____class__lambda_8b3bdacfa7480f205f16cb49964db269(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x693d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_63911f43cc86614963252b1f423aad40>@@AEAV<lambda_522ac1b1e1a1180d6f374a882b81d1c8>@@V<lambda_6da5eaf298b4749753c721cc8c61e051>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_63911f43cc86614963252b1f423aad40>@@AEAV<lambda_522ac1b1e1a1180d6f374a882b81d1c8>@@$$QEAV<lambda_6da5eaf298b4749753c721cc8c61e051>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_63911f43cc86614963252b1f423aad40___class__lambda_522ac1b1e1a1180d6f374a882b81d1c8_____class__lambda_6da5eaf298b4749753c721cc8c61e051(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6962c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_a37b2b86f63e897a80ea819b0eb08c01>@@AEAV<lambda_38ce7e780aa69e748d6df282ebc68efe>@@V<lambda_99fb1378e971ab6e7edea83e3a7a83a2>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a37b2b86f63e897a80ea819b0eb08c01>@@AEAV<lambda_38ce7e780aa69e748d6df282ebc68efe>@@$$QEAV<lambda_99fb1378e971ab6e7edea83e3a7a83a2>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_a37b2b86f63e897a80ea819b0eb08c01___class__lambda_38ce7e780aa69e748d6df282ebc68efe_____class__lambda_99fb1378e971ab6e7edea83e3a7a83a2(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x699a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_8c7fe0501b21a3d651df18af1281dd99>@@AEAV<lambda_1e7e4d1273646f0421e1a651ace3f6b8>@@V<lambda_c9c67eda4188d8fc3f34e64078023a71>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_8c7fe0501b21a3d651df18af1281dd99>@@AEAV<lambda_1e7e4d1273646f0421e1a651ace3f6b8>@@$$QEAV<lambda_c9c67eda4188d8fc3f34e64078023a71>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_8c7fe0501b21a3d651df18af1281dd99___class__lambda_1e7e4d1273646f0421e1a651ace3f6b8_____class__lambda_c9c67eda4188d8fc3f34e64078023a71(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a1c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_parse_mode_x@@YA_NAEAU__acrt_stdio_stream_mode@@@Z
pub unsafe fn acrt_stdio_parse_mode_x(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7057c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_842d9ff0dc9ef11c61343bbaebe7f885>@@AEAV<lambda_c5860995281e5c4ce005b3de8f5874ee>@@V<lambda_d90129c13df834fdcbf8d2b88dafcf2d>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_842d9ff0dc9ef11c61343bbaebe7f885>@@AEAV<lambda_c5860995281e5c4ce005b3de8f5874ee>@@$$QEAV<lambda_d90129c13df834fdcbf8d2b88dafcf2d>@@@Z
pub unsafe fn crt_seh_guarded_call_void_operator___class__lambda_842d9ff0dc9ef11c61343bbaebe7f885___class__lambda_c5860995281e5c4ce005b3de8f5874ee_____class__lambda_d90129c13df834fdcbf8d2b88dafcf2d(this: *mut crt_seh_guarded_call_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x70638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z
pub unsafe fn acrt_stdio_char_traits_char_validate_stream_is_ansi_if_required(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x70b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_082dd7c0feb7dbdaf245f261e54a6583>@@AEAV<lambda_f3caf1ecae5fe01a9a1a6239afa44510>@@V<lambda_c640b76c0755ae85b317b35c67c61e6b>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_082dd7c0feb7dbdaf245f261e54a6583>@@AEAV<lambda_f3caf1ecae5fe01a9a1a6239afa44510>@@$$QEAV<lambda_c640b76c0755ae85b317b35c67c61e6b>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_082dd7c0feb7dbdaf245f261e54a6583___class__lambda_f3caf1ecae5fe01a9a1a6239afa44510_____class__lambda_c640b76c0755ae85b317b35c67c61e6b(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x723c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_1c23a5dd5e46d7c5fbe45428cfdcd388>@@AEAV<lambda_ad9c22e73f4850e44729a5f831ae9ec1>@@V<lambda_13a597834fd3cef18bd4341e137232db>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_1c23a5dd5e46d7c5fbe45428cfdcd388>@@AEAV<lambda_ad9c22e73f4850e44729a5f831ae9ec1>@@$$QEAV<lambda_13a597834fd3cef18bd4341e137232db>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_1c23a5dd5e46d7c5fbe45428cfdcd388___class__lambda_ad9c22e73f4850e44729a5f831ae9ec1_____class__lambda_13a597834fd3cef18bd4341e137232db(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x75384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x753f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x75464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x754d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x75544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x755b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x75624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x760b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x760f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76144);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76184);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x761c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 {
    let address = crate::resolve(0x7659c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x765dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_char_get(this: *mut crt_stdio_input_stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x7661c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_get(this: *mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x76644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x7677c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x768b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x769c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x76ac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x76bc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x76c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x76ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x76e4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x76ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x76efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x770a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x770d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x77108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_char_unget(this: *mut crt_stdio_input_stream_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x77144);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x77168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x77194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x77194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x77194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x77194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_0d412022a4b28cc8a401ea49574e8ae6>@@AEAV<lambda_a775ed57af18ba8e4d5dc780aa9068fe>@@V<lambda_975a71a6baa488a08f4e15f6b0339b9e>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_0d412022a4b28cc8a401ea49574e8ae6>@@AEAV<lambda_a775ed57af18ba8e4d5dc780aa9068fe>@@$$QEAV<lambda_975a71a6baa488a08f4e15f6b0339b9e>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_0d412022a4b28cc8a401ea49574e8ae6___class__lambda_a775ed57af18ba8e4d5dc780aa9068fe_____class__lambda_975a71a6baa488a08f4e15f6b0339b9e(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x775e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_55577cdf4457e05136e8c1bc6549f697>@@AEAV<lambda_ee59099aa97e0ff6f003b984c1584058>@@V<lambda_cd4250c7ac9eb50c05cf8bb6b444cf42>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_55577cdf4457e05136e8c1bc6549f697>@@AEAV<lambda_ee59099aa97e0ff6f003b984c1584058>@@$$QEAV<lambda_cd4250c7ac9eb50c05cf8bb6b444cf42>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_55577cdf4457e05136e8c1bc6549f697___class__lambda_ee59099aa97e0ff6f003b984c1584058_____class__lambda_cd4250c7ac9eb50c05cf8bb6b444cf42(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_74b93660f2d9eb3fb15c5de9eff9db7b>@@AEAV<lambda_32f117a32e8f8eb613cbf2ca819ed45e>@@V<lambda_7322894ee7c8a2d41153fedefeab09e3>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_74b93660f2d9eb3fb15c5de9eff9db7b>@@AEAV<lambda_32f117a32e8f8eb613cbf2ca819ed45e>@@$$QEAV<lambda_7322894ee7c8a2d41153fedefeab09e3>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_74b93660f2d9eb3fb15c5de9eff9db7b___class__lambda_32f117a32e8f8eb613cbf2ca819ed45e_____class__lambda_7322894ee7c8a2d41153fedefeab09e3(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x776c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_a62c933ada0517137acf5807a1eeac1f>@@AEAV<lambda_a31071773b9a94e445cbd5d04ef99106>@@V<lambda_56065050dbf3ada7e59a83db45153de3>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a62c933ada0517137acf5807a1eeac1f>@@AEAV<lambda_a31071773b9a94e445cbd5d04ef99106>@@$$QEAV<lambda_56065050dbf3ada7e59a83db45153de3>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_a62c933ada0517137acf5807a1eeac1f___class__lambda_a31071773b9a94e445cbd5d04ef99106_____class__lambda_56065050dbf3ada7e59a83db45153de3(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_d1aaa8c864b24422b55e9201296d78b9>@@AEAV<lambda_a2288fdbbd702c8f223b438290af01a4>@@V<lambda_4f4c57057ae4c2bc431a3fc6ace2791f>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d1aaa8c864b24422b55e9201296d78b9>@@AEAV<lambda_a2288fdbbd702c8f223b438290af01a4>@@$$QEAV<lambda_4f4c57057ae4c2bc431a3fc6ace2791f>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_d1aaa8c864b24422b55e9201296d78b9___class__lambda_a2288fdbbd702c8f223b438290af01a4_____class__lambda_4f4c57057ae4c2bc431a3fc6ace2791f(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x777a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_e823f95267a816de70ce630183b86bc2>@@AEAV<lambda_7e489fec146d5348dbc86d3cce37c1b5>@@V<lambda_57931389d27d3dce8b0bd13c3d0d8333>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_e823f95267a816de70ce630183b86bc2>@@AEAV<lambda_7e489fec146d5348dbc86d3cce37c1b5>@@$$QEAV<lambda_57931389d27d3dce8b0bd13c3d0d8333>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_e823f95267a816de70ce630183b86bc2___class__lambda_7e489fec146d5348dbc86d3cce37c1b5_____class__lambda_57931389d27d3dce8b0bd13c3d0d8333(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77e24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77e24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77e24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78074);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78074);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78074);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x782c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x782c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x782c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x782f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7838c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x784c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7852c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x78594);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_force_decimal_point(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x78dc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x78f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x79208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x79558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x797ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x79b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x79d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7a088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7a2cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a5e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a5e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a76c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7a8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7aa74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ac1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ac1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7adc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7af6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7af6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b1ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7b64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7b900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7b900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bb9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7be44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7be44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7be44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bf50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7c0e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7c0e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7c0e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c48c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c48c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c48c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7c6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7c6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7c6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7c9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7c9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7c9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7c9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7cb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7cb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7cb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ced4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ced4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ced4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d02c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d02c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d02c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_stream_output_adapter_char_validate(this: *const crt_stdio_output_stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d2f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_validate(this: *const crt_stdio_output_stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d32c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d4d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d4d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d4d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d64c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d6dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_char_write_character(this: *const crt_stdio_output_stream_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7d76c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char, i8, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_stream_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7d7b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7da7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_char_write_string(this: *const crt_stdio_output_stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7db2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dbe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_047e091329b3cc2dd92c1150cfbc4be8>@@AEAV<lambda_3126a0d026c48c72336a1719c85146ae>@@V<lambda_8e8daf2dfdb49c56842017fc8f5e8e6a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_047e091329b3cc2dd92c1150cfbc4be8>@@AEAV<lambda_3126a0d026c48c72336a1719c85146ae>@@$$QEAV<lambda_8e8daf2dfdb49c56842017fc8f5e8e6a>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_047e091329b3cc2dd92c1150cfbc4be8___class__lambda_3126a0d026c48c72336a1719c85146ae_____class__lambda_8e8daf2dfdb49c56842017fc8f5e8e6a(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_2f83a2a1986a37a798595b5ae3dfb15a>@@AEAV<lambda_65123f7c9d6f4a18edfa2b860f737003>@@V<lambda_39f88bc36d3cf8c3d3f84f87ff1ba7e6>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_2f83a2a1986a37a798595b5ae3dfb15a>@@AEAV<lambda_65123f7c9d6f4a18edfa2b860f737003>@@$$QEAV<lambda_39f88bc36d3cf8c3d3f84f87ff1ba7e6>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_2f83a2a1986a37a798595b5ae3dfb15a___class__lambda_65123f7c9d6f4a18edfa2b860f737003_____class__lambda_39f88bc36d3cf8c3d3f84f87ff1ba7e6(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_1c6ca64d9ae1cace63c84520b332f29a>@@AEAV<lambda_310477c8b9c73405e9396a64630870ce>@@V<lambda_f40f30ba3dc10a24f20dfcf11c9cb86d>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_1c6ca64d9ae1cace63c84520b332f29a>@@AEAV<lambda_310477c8b9c73405e9396a64630870ce>@@$$QEAV<lambda_f40f30ba3dc10a24f20dfcf11c9cb86d>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_1c6ca64d9ae1cace63c84520b332f29a___class__lambda_310477c8b9c73405e9396a64630870ce_____class__lambda_f40f30ba3dc10a24f20dfcf11c9cb86d(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_d265a56fd53178511ad8d53ccbe8cacc>@@AEAV<lambda_e7c03df1dbe441d4546fa0d4addf2a3b>@@V<lambda_2bb2bbfcf70780ed7695a5eb217f139a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d265a56fd53178511ad8d53ccbe8cacc>@@AEAV<lambda_e7c03df1dbe441d4546fa0d4addf2a3b>@@$$QEAV<lambda_2bb2bbfcf70780ed7695a5eb217f139a>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_d265a56fd53178511ad8d53ccbe8cacc___class__lambda_e7c03df1dbe441d4546fa0d4addf2a3b_____class__lambda_2bb2bbfcf70780ed7695a5eb217f139a(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_6e22d46d67e7917d5b113de3c7b220c9>@@AEAV<lambda_0e390f7c37d3744d79bcfd410ba158da>@@V<lambda_b9da3420dce65e82bb3b571c3db00168>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_6e22d46d67e7917d5b113de3c7b220c9>@@AEAV<lambda_0e390f7c37d3744d79bcfd410ba158da>@@$$QEAV<lambda_b9da3420dce65e82bb3b571c3db00168>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_6e22d46d67e7917d5b113de3c7b220c9___class__lambda_0e390f7c37d3744d79bcfd410ba158da_____class__lambda_b9da3420dce65e82bb3b571c3db00168(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z
pub unsafe fn crt_stdio_path_requires_backslash(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7f33c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z
pub unsafe fn crt_stdio_path_requires_backslash_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7f394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_time_is_day_valid@@YA_NHHH@Z
pub unsafe fn crt_time_is_day_valid(p0: i32, p1: i32, p2: i32) -> bool {
    let address = crate::resolve(0x81570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, i32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x966b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x966b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x966b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9674c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9674c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9674c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x967e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x967e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x967e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x969ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x969ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x969ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x96a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x96a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x96a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x96b14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x96b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x96d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x96e4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x970d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x97408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x97680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x978ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x97b94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x980b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x98d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x98dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x98dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9901c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9901c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9901c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9901c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x99178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x99178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x99178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x993a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x993a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x993a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x994b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x994b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x994b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x994b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x995fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x995fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x995fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x99730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x99730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x99730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$console_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z
pub unsafe fn crt_stdio_output_console_output_adapter_char_write_character(this: *const crt_stdio_output_console_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x997c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_console_output_adapter_char, i8, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$console_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z
pub unsafe fn crt_stdio_output_console_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_console_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x997e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_console_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x99818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x99818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x99818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x998ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x998ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x998ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$console_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_console_output_adapter_char_write_string(this: *const crt_stdio_output_console_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9999c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_console_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$console_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_console_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x99a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_console_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9c1e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9c258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9c2c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9c338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9c974);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9c9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9c9f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9ca38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () {
    let address = crate::resolve(0x9ca7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x9ca7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () {
    let address = crate::resolve(0x9ca7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x9ca7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$console_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_console_input_adapter_char_get(this: *mut crt_stdio_input_console_input_adapter_char) -> i32 {
    let address = crate::resolve(0x9cb2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_console_input_adapter_wchar_t_get(this: *mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x9cb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 {
    let address = crate::resolve(0x9cb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x9cbb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 {
    let address = crate::resolve(0x9cca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x9cdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9ceac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9cfac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9d0ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9d130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x9d1b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9d2e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9d348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$console_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_console_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_console_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x9d39c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x9d3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x9d400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_964a5dbffd41b5aa0d45fdb7180ac8f3>@@AEAV<lambda_76b7ce3881063c72d9d9c3f590a24f96>@@V<lambda_c561a53cc468f5ddf59968495e70c67a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_964a5dbffd41b5aa0d45fdb7180ac8f3>@@AEAV<lambda_76b7ce3881063c72d9d9c3f590a24f96>@@$$QEAV<lambda_c561a53cc468f5ddf59968495e70c67a>@@@Z
pub unsafe fn crt_seh_guarded_call_int_operator___class__lambda_964a5dbffd41b5aa0d45fdb7180ac8f3___class__lambda_76b7ce3881063c72d9d9c3f590a24f96_____class__lambda_c561a53cc468f5ddf59968495e70c67a(this: *mut crt_seh_guarded_call_int, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f14c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_int, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_0384895ae1aa6ccbfe369a30d6ca2ef7>@@AEAV<lambda_9e0b6ab72a5b3ae37ad997d08b519f50>@@V<lambda_7e22f70504d73c22058e5832bde5914f>@@@?$__crt_seh_guarded_call@G@@QEAAG$$QEAV<lambda_0384895ae1aa6ccbfe369a30d6ca2ef7>@@AEAV<lambda_9e0b6ab72a5b3ae37ad997d08b519f50>@@$$QEAV<lambda_7e22f70504d73c22058e5832bde5914f>@@@Z
pub unsafe fn crt_seh_guarded_call_unsigned_short_operator___class__lambda_0384895ae1aa6ccbfe369a30d6ca2ef7___class__lambda_9e0b6ab72a5b3ae37ad997d08b519f50_____class__lambda_7e22f70504d73c22058e5832bde5914f(this: *mut crt_seh_guarded_call_unsigned_short, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x9f2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_unsigned_short, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z
pub unsafe fn crt_char_traits_char_set_variable_in_environment_nolock_char____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z
pub unsafe fn crt_char_traits_wchar_t_set_variable_in_environment_nolock_wchar_t____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??$?RV<lambda_a22f0c497e5168315e06dae667770027>@@AEAV<lambda_a094494068278ba5130ab06e1292f60a>@@V<lambda_24dc10c13f43218c635520766e23e324>@@@?$__crt_seh_guarded_call@_N@@QEAA_N$$QEAV<lambda_a22f0c497e5168315e06dae667770027>@@AEAV<lambda_a094494068278ba5130ab06e1292f60a>@@$$QEAV<lambda_24dc10c13f43218c635520766e23e324>@@@Z
pub unsafe fn crt_seh_guarded_call_bool_operator___class__lambda_a22f0c497e5168315e06dae667770027___class__lambda_a094494068278ba5130ab06e1292f60a_____class__lambda_24dc10c13f43218c635520766e23e324(this: *mut crt_seh_guarded_call_bool, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xa2a04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_seh_guarded_call_bool, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

