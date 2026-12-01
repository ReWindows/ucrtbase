//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x1020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x1088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x10d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float___float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> f32 {
    let address = crate::resolve(0x11b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double___double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> f64 {
    let address = crate::resolve(0x11b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x13d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x1414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____double__int__char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_crop_zeroes(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int______cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x261c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x2f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x2f7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x2f7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x2ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x2ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x3118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x325c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x325c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x3310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x344c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x344c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x351c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x360c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x3850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x3b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x3cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x3d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x3f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@__crt_deferred_errno_cache@@QEAAAEAHXZ
pub unsafe fn crt_deferred_errno_cache_get(this: *mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_character(this: *const crt_stdio_output_string_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x42ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, i8, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_string(this: *const crt_stdio_output_string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x439c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char_ctor_class___crt_stdio_output__stream_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char_ctor_class___crt_stdio_output__string_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ
pub unsafe fn crt_stdio_output_formatting_buffer_scratch_data_char(this: *mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x46a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x5650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x58ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x6510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x67ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x67ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x67ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x67ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x67ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x6868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x69dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x6ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x6ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> i32 {
    let address = crate::resolve(0x7f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____int____cdecl____void____struct__onexit_table_t____int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x8460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___unsigned_short__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x8580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?enter_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_enter_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x87d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?leave_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_leave_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x8830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x942c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xb4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t_____struct__onexit_table_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xbec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xc1d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___unsigned_short_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xc228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xcd5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xd720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xd9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0xe010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0xe010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0xe034);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0xe108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_LocaleUpdate@@QEAA@QEAU__crt_locale_pointers@@@Z
pub unsafe fn LocaleUpdate_LocaleUpdate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xed90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_LocaleUpdate@@QEAA@XZ
pub unsafe fn LocaleUpdate_LocaleUpdate_2(this: *mut LocaleUpdate) -> () {
    let address = crate::resolve(0xeee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LocaleUpdate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf8ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset() -> () {
    let address = crate::resolve(0xfadc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?is_os_call@__crt_state_management@@YA_NXZ
pub unsafe fn crt_state_management_is_os_call(this: *mut crt_state_management) -> bool {
    let address = crate::resolve(0xfb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0xfd90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_scoped_stack_ptr@U_INPUT_RECORD@@@@QEAA@XZ
pub unsafe fn crt_scoped_stack_ptr_struct__INPUT_RECORD_crt_scoped_stack_ptr_struct__INPUT_RECORD(this: *mut crt_scoped_stack_ptr_struct__INPUT_RECORD) -> () {
    let address = crate::resolve(0x10400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_scoped_stack_ptr_struct__INPUT_RECORD) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_scoped_stack_ptr@_W@@QEAA@XZ
pub unsafe fn crt_scoped_stack_ptr_wchar_t_crt_scoped_stack_ptr_wchar_t(this: *mut crt_scoped_stack_ptr_wchar_t) -> () {
    let address = crate::resolve(0x10400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_scoped_stack_ptr_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x10738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x1162c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x116b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_literal_character(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x1170c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x11770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x117d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x1189c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x11924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x119a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_advance(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x11a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 {
    let address = crate::resolve(0x11da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x11ddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x11dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () {
    let address = crate::resolve(0x11e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_string_input_adapter_char_get(this: *mut crt_stdio_input_string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x11e44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_string_input_adapter_char_unget(this: *mut crt_stdio_input_string_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x11e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_c_string_character_source_char_unget(this: *mut crt_strtox_c_string_character_source_char, p0: i8) -> () {
    let address = crate::resolve(0x14b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z
pub unsafe fn acrt_stdio_parse_mode_plus(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x15e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____int___wchar_t_const____wchar_t_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1650c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@DU__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_char__struct___crt_internal_free_policy_crt_unique_heap_ptr_char__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_char__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x18684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_char__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@U__acrt_ptd@@U__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy_crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x18684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_struct___acrt_ptd__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@U__crt_lc_time_data@@U__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy_crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x18684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_struct___crt_lc_time_data__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_unique_heap_ptr@_WU__crt_internal_free_policy@@@@QEAA@XZ
pub unsafe fn crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy_crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy(this: *mut crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy) -> () {
    let address = crate::resolve(0x18684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int___unsigned_int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19828);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____double___double__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x198b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char________char________int_______struct__iobuf____char________char________int______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a1dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node_____struct___type_info_node____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int___char_const____char______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x1a4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const_____struct_tm____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a9d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const_____char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a9d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const____wchar_t_______wchar_t____wchar_t_const____wchar_t______wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ab88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x1acc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x1ad18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_c_string_character_source_wchar_t_unget(this: *mut crt_strtox_c_string_character_source_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x1bca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1ca18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_const____struct___std_exception_data_____struct___std_exception_data_const____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1cabc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____int___int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x1cb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ccd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_get(this: *mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x1cf58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x1cf78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____void____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x1d3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> f32 {
    let address = crate::resolve(0x1d464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> f64 {
    let address = crate::resolve(0x1d464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type_info_data____struct___type_info_node_____struct___std_type_info_data____struct___type_info_node____char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d95c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1da30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1da30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1da78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1defc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__char_const_____int__char_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e06c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@H@@YA_NH@Z
pub unsafe fn crt_time_is_leap_year_int(p0: i32) -> bool {
    let address = crate::resolve(0x1f6dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_elapsed_leap_years@H@@YAHH@Z
pub unsafe fn crt_time_elapsed_leap_years_int(p0: i32) -> i32 {
    let address = crate::resolve(0x1f71c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x206a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x206f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x20914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x20bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20da4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_ctor_class___crt_stdio_output__stream_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_ctor_class___crt_stdio_output__string_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_ExecutionInCatch@@YAHPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn ExecutionInCatch(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x393c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_GetEstablisherFrame@@YAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z
pub unsafe fn GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_GetRangeOfTrysToCheck@@YAPEBU_s_TryBlockMapEntry@@PEA_KPEBU_s_FuncInfo@@HHPEAI2PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn GetRangeOfTrysToCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__FrameUnwindToEmptyState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction0@@YAXQEAX0@Z
pub unsafe fn CallMemberFunction0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x39b54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction1@@YAXQEAX00@Z
pub unsafe fn CallMemberFunction1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a7fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction2@@YAXQEAX00H@Z
pub unsafe fn CallMemberFunction2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x3a808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEAPEBDD@Z
pub unsafe fn DName_DName(p0: *mut ::core::ffi::c_void, p1: i8) -> () {
    let address = crate::resolve(0x3c47c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEAV0@@Z
pub unsafe fn DName_DName_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEBD@Z
pub unsafe fn DName_DName_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c5dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0pcharNode@@QEAA@PEBDH@Z
pub unsafe fn pcharNode_pcharNode(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3c74c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??4DName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c7d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??BUnDecorator@@QEAAPEADXZ
pub unsafe fn UnDecorator_operator_char(this: *mut UnDecorator) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UnDecorator) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@AEBV0@@Z
pub unsafe fn DName_operator_2(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@D@Z
pub unsafe fn DName_operator_3(this: *mut DName, p0: i8) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cb14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, i8) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator_4(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cb94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z
pub unsafe fn Replicator_operator(this: *mut Replicator, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cc8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Replicator, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@DName@@AEAAXPEBVDNameNode@@@Z
pub unsafe fn DName_append(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ccf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?doPchar@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3daa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@DNameStatusNode@@UEBADXZ
pub unsafe fn DNameStatusNode_getLastChar(this: *const DNameStatusNode) -> i8 {
    let address = crate::resolve(0x3fd00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@charNode@@UEBADXZ
pub unsafe fn charNode_getLastChar(this: *const charNode) -> i8 {
    let address = crate::resolve(0x3fd10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pDNameNode@@UEBADXZ
pub unsafe fn pDNameNode_getLastChar(this: *const pDNameNode) -> i8 {
    let address = crate::resolve(0x3fd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pairNode@@UEBADXZ
pub unsafe fn pairNode_getLastChar(this: *const pairNode) -> i8 {
    let address = crate::resolve(0x3fd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pcharNode@@UEBADXZ
pub unsafe fn pcharNode_getLastChar(this: *const pcharNode) -> i8 {
    let address = crate::resolve(0x3fd90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getNumberOfDimensions@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getNumberOfDimensions() -> i32 {
    let address = crate::resolve(0x3ff14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DName@@QEBAPEADPEADH@Z
pub unsafe fn DName_getString(this: *const DName, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4125c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DName, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z
pub unsafe fn DNameStatusNode_getString(this: *const DNameStatusNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x412f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@charNode@@UEBAPEADPEAD0@Z
pub unsafe fn charNode_getString(this: *const charNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pDNameNode@@UEBAPEADPEAD0@Z
pub unsafe fn pDNameNode_getString(this: *const pDNameNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pairNode@@UEBAPEADPEAD0@Z
pub unsafe fn pairNode_getString(this: *const pairNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pcharNode@@UEBAPEADPEAD0@Z
pub unsafe fn pcharNode_getString(this: *const pcharNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x413e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getTypeEncoding@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getTypeEncoding() -> i32 {
    let address = crate::resolve(0x41e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?length@DNameStatusNode@@UEBAHXZ
pub unsafe fn DNameStatusNode_length(this: *const DNameStatusNode) -> i32 {
    let address = crate::resolve(0x42670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@charNode@@UEBAHXZ
pub unsafe fn charNode_length(this: *const charNode) -> i32 {
    let address = crate::resolve(0x42680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pDNameNode@@UEBAHXZ
pub unsafe fn pDNameNode_length(this: *const pDNameNode) -> i32 {
    let address = crate::resolve(0x42690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pairNode@@UEBAHXZ
pub unsafe fn pairNode_length(this: *const pairNode) -> i32 {
    let address = crate::resolve(0x426c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pcharNode@@UEBAHXZ
pub unsafe fn pcharNode_length(this: *const pcharNode) -> i32 {
    let address = crate::resolve(0x42720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__GetCurrentState@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn GetCurrentState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__GetUnwindTryBlock@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn GetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__SetState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn SetState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x43cfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__SetUnwindTryBlock@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn SetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x43d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__StateFromControlPc@@YAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44a88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_mbs_to_wcs_cp@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@I@Z
pub unsafe fn acrt_mbs_to_wcs_cp_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x44ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ
pub unsafe fn acrt_get_utf8_acp_compatibility_codepage() -> u32 {
    let address = crate::resolve(0x44bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_convert_wcs_mbs@D_W$$A6A_KPEA_WPEBD_KPEAU__crt_locale_pointers@@@ZU__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@A6A_KPEA_WPEBD_KPEAU__crt_locale_pointers@@@Z5@Z
pub unsafe fn acrt_convert_wcs_mbs_char__wchar_t__uint64_t___cdecl__wchar_t____char_const____uint64_t__struct___crt_locale_pointers_____struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_wcs_to_mbs_cp@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@I@Z
pub unsafe fn acrt_wcs_to_mbs_cp_struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x451d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@QEAA@XZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing_crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x465d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@QEAA@XZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing_crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x465d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x465dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x465dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_wide@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_wide_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4694c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_wide@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_wide_struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x469e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_wide@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_wide_struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46a54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEBQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@?$__crt_char_traits@D@@SAHAEBQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn crt_char_traits_char_get_full_path_name_char_const___const____class___crt_win32_buffer_char__struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEBQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@?$__crt_char_traits@D@@SAHAEBQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_char_get_full_path_name_char_const___const____class___crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEBQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@?$__crt_char_traits@_W@@SAHAEBQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn crt_char_traits_wchar_t_get_full_path_name_wchar_t_const___const____class___crt_win32_buffer_wchar_t__struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEBQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@?$__crt_char_traits@_W@@SAHAEBQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_wchar_t_get_full_path_name_wchar_t_const___const____class___crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46b48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAA@XZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x46b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAA@XZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x46b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x46b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x46b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46c64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_current_directory_wide@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_current_directory_wide_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_current_directory@AEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@?$__crt_char_traits@D@@SAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_char_get_current_directory_class___crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_current_directory@AEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@@?$__crt_char_traits@_W@@SAHAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_wchar_t_get_current_directory_class___crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEAY03DAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@?$__crt_char_traits@D@@SAHAEAY03DAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn crt_char_traits_char_get_full_path_name_char_____4___class___crt_win32_buffer_char__struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEAY03DAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@?$__crt_char_traits@D@@SAHAEAY03DAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_char_get_full_path_name_char_____4___class___crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEAY03_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@?$__crt_char_traits@_W@@SAHAEAY03_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn crt_char_traits_wchar_t_get_full_path_name_wchar_t_____4___class___crt_win32_buffer_wchar_t__struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$get_full_path_name@AEAY03_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@?$__crt_char_traits@_W@@SAHAEAY03_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn crt_char_traits_wchar_t_get_full_path_name_wchar_t_____4___class___crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset_2(this: *mut crt_state_management_scoped_global_state_reset) -> () {
    let address = crate::resolve(0x538ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management_scoped_global_state_reset) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x53900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_validate(this: *const crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x53b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_advance(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x53ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x53d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x53d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x53d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x53d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x53d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () {
    let address = crate::resolve(0x53d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x53d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () {
    let address = crate::resolve(0x53d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x53d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x53d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float___float__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i16 {
    let address = crate::resolve(0x53db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double___double__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i16 {
    let address = crate::resolve(0x53e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____double_____short____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x53e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____long_double_____short____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x53e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x53ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x53f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x53f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____float__long___float____float__long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: f32, p3: i32) -> i16 {
    let address = crate::resolve(0x53fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, f32, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x54010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x5404c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x54098);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x540e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____short___long_double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x54120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____long___long_double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x5416c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> u16 {
    let address = crate::resolve(0x54214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf_____struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x54250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x5429c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x542dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct___crt_locale_pointers_____unsigned_short__struct___crt_locale_pointers____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x54328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct__iobuf_____unsigned_short__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x54328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__iobuf_____wchar_t__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x54328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32) -> i32 {
    let address = crate::resolve(0x54384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct___crt_locale_pointers_____unsigned_char__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x543cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short___unsigned_short__unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> i32 {
    let address = crate::resolve(0x54424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short__struct___crt_locale_pointers_____unsigned_short__unsigned_short__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x544dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x54534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_locale_pointers_____int__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x545e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5462c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32____int__struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64____int__struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x546bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____int__struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5474c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____int__struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x547dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___int__void____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x54824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_int___int__void_const____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x5487c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x549d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_pointers_____int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCEPTION_POINTERS_____unsigned_long__struct__EXCEPTION_POINTERS____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x54a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> i32 {
    let address = crate::resolve(0x54ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> i32 {
    let address = crate::resolve(0x54b14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x54f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___crt_locale_pointers_____char____wchar_t__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____struct___crt_locale_pointers_____char_const____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x552e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x552e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x552e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int___int____unsigned_int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> i32 {
    let address = crate::resolve(0x553c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__int__int___int____char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x554e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int__int__int___int____wchar_t_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x5554c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_int__unsigned_int___unsigned_int____unsigned_int__unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> i32 {
    let address = crate::resolve(0x555b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5560c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char_const_____char______uint64_t____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x556e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const_____struct__iobuf______char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5571c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const____struct__iobuf_____struct__iobuf______char_const____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const_____struct__iobuf______wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x557d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf_____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wchar_t_const_____wchar_t______uint64_t____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x558d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____struct__LDOUBLE____char____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char____struct___crt_locale_pointers_____struct__LDOUBLE____char____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55ac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int___struct__iobuf____long__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x55b9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_____struct__iobuf____int64_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_const_____struct__iobuf____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int___struct__timespec32___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x55d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int___struct__timespec64___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x55d48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int___char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32) -> i32 {
    let address = crate::resolve(0x565d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int__int____int___char_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x56634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf32____char_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x566a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf64____char_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x566f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5673c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32____char_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32i64____char_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x567d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64____char_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64i32____char_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5686c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____struct_tm____long_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x56b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wchar_t_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x56b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int__int__int____int___wchar_t_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x56bdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf32____wchar_t_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf64____wchar_t_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__iobuf_____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32____wchar_t_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32i64____wchar_t_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64____wchar_t_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56dc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64i32____wchar_t_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x571f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct__diskfree_t_____unsigned_int__struct__diskfree_t____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x57238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____struct_tm____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x57280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsigned_int___struct_tm____unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x572bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const_____unsigned_char_const____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x57304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x57340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x5738c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int___int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x5738c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x573d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float___float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x5742c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double___double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x5742c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____float___float__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x5742c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x574d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x574d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int___char_const____char______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x575d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5762c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5768c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x576ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x57720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x57720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x57720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x57720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___float__unsigned_int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: u32) -> f32 {
    let address = crate::resolve(0x5777c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, u32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__float___float__float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: f32) -> f32 {
    let address = crate::resolve(0x577c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____float__float__int____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x57830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x578e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int___float__float_const____int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void, p3: i32) -> f32 {
    let address = crate::resolve(0x5792c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x57988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char_______char_const____char______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x579d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x57a28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x57a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x57ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: f64) -> f64 {
    let address = crate::resolve(0x57bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> f64 {
    let address = crate::resolve(0x57c14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___double__unsigned_int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: u32) -> f64 {
    let address = crate::resolve(0x57c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, u32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_____double__double____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57d54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_const____int___double__double_const____int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void, p3: i32) -> f64 {
    let address = crate::resolve(0x57da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______char_const____char______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57e54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57f14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57f6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x57fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__double___double__double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: f64) -> f64 {
    let address = crate::resolve(0x5817c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__int_____double__double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x581e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_long______cdecl____void___long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char__________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int___int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5842c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____int___unsigned_long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int_____double__int__int____int____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x584c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iobuf_____char____int__struct__iobuf____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____char____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x585dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const____char_______char____char_const____char______char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____struct_tm_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5872c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_____unsigned_char____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____int64_t_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int___unsigned_char____unsigned_int__unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5886c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int__struct___crt_locale_pointers_____unsigned_char____unsigned_int__struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x588b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char_______unsigned_char____unsigned_char_const____unsigned_char______unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x589d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const_____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58aec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__wchar_t_const_____int__wchar_t_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_____int__char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_const_____int__wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____int___char_const____char_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____struct__iobuf_____char_const____char_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_locale_pointers_____char____struct___crt_locale_pointers____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____struct___crt_locale_pointers_____unsigned_char____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const_____char_const____char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___crt_locale_pointers_____wchar_t____struct___crt_locale_pointers____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58db8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____struct__iobuf_____wchar_t_const____wchar_t_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58edc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58fbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x590f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___int__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const_____int__wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x591a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int___long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x591ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar_t____int___unsigned_long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x592a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struct__iobuf_____wchar_t____int__struct__iobuf____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x592f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const_____wchar_t____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5934c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t___wchar_t____wchar_t__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x594e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____struct_tm_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int64_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int___unsigned_char_const____unsigned_int__unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x59654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int__struct___crt_locale_pointers_____unsigned_char_const____unsigned_int__struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x596b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x59720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x59764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char____char____int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x597a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_const____char_const____char_const_____char____char_const____char_const____char_const____char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x597f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x598a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointers_____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5993c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59978);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x599b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char_____struct__iobuf____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x599fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const_____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59a44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const____char_____char_const____char_const____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59aac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char____char____char_____char_const____char____char____char____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_const____wchar_t_____wchar_t_const____wchar_t_const____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59bc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t_____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5a1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_sopen@@YAHQEBDHHH@Z
pub unsafe fn sopen(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x5ab98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ
pub unsafe fn crt_strtox_floating_point_value_as_float(this: *const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x62f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_infinity(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x62f5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_zero(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x62fa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z
pub unsafe fn acrt_stdio_char_traits_char_validate_stream_is_ansi_if_required(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x70fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x76244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x762b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7632c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x763a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x76414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x76488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x764fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x76570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76ef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76f2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x76fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x77088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ
pub unsafe fn crt_stdio_input_scanset_storage_2_data(this: *const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x77394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 {
    let address = crate::resolve(0x773dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x77418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_char_get(this: *mut crt_stdio_input_stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x77454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_get(this: *mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x77474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x7753c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x77608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x776bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x777b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x778ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x77934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x779bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_state(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x77a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x77ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x77be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x77c3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x77c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x77e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z
pub unsafe fn crt_stdio_input_scanset_buffer_wchar_t_test(this: *const crt_stdio_input_scanset_buffer_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7801c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_buffer_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x7804c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x78080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_char_unget(this: *mut crt_stdio_input_stream_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x780b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x780d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7893c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7893c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7893c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x789c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78b94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x78fec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79074);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x791b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7932c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7952c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x795b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x795b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x795b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x795b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x79638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x796f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x796f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x796f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7977c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7983c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7983c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7983c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x79864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x798f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x79960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_force_decimal_point(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7a3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7a498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7a6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7a97c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7ab90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7ae54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7b098);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7b3a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7b898);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7ba0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bd18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bd18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7beb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7beb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7c100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7c364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cb3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7cba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ce10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7ce94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7ce94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7ce94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d09c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d3f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d3f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d3f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d3f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7d3f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7d54c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7d61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7d61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7d61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7d61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7d7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d93c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7d9c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7da84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7da84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7dcbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7dcbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ddac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dedc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dedc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7dedc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7dfc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7dfc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e0b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_stream_output_adapter_char_validate(this: *const crt_stdio_output_stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e1e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_validate(this: *const crt_stdio_output_stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e3e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7e478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_state_for_type_case_a@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_state_for_type_case_a(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7e50c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_ND@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_char_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7e5ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_W@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7e5ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7e62c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7e62c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7e62c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7e754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char_write_string_impl(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7e8fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_string_impl(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7e99c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z
pub unsafe fn crt_stdio_path_requires_backslash(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x80008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z
pub unsafe fn crt_stdio_path_requires_backslash_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x80050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x91f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x91f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9200c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9200c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x92094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x92094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x92094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9211c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9211c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x92224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x92224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x92224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x92250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9241c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x92478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x925e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x927e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x92aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x92ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x92ec8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x931a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x933d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x933d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x933d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x93460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x93460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x935d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x93748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x93748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x938e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x93a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x93a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x93c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x93eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x93eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9413c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x943dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x943dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x943dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x943dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x947bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x947bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x947bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x948a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x948a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x949f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x949f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x949f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x94d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x94eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x94eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x94eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x94fac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x94fac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x950ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x950ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x950ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x951c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x951c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x951c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x951c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x95284);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x95284);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x953cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x953cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x953cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x9549c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x9549c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x9549c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char_write_string_impl(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x95554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_string_impl(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x955f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x97d0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x97d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x97df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x97e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x984bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x984f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9852c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x98564);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_console_input_adapter_wchar_t_get(this: *mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x98624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 {
    let address = crate::resolve(0x98648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x98680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 {
    let address = crate::resolve(0x9875c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x98804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x988a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9899c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x98a94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x98b1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98ba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_state(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x98c0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x98dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x98e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x98ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_time_is_day_valid@@YA_NHHH@Z
pub unsafe fn crt_time_is_day_valid(p0: i32, p1: i32, p2: i32) -> bool {
    let address = crate::resolve(0xa21d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, i32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@J@@YA_NJ@Z
pub unsafe fn crt_time_is_leap_year_long(p0: i32) -> bool {
    let address = crate::resolve(0xa35a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z
pub unsafe fn crt_char_traits_char_set_variable_in_environment_nolock_char____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa5420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z
pub unsafe fn crt_char_traits_wchar_t_set_variable_in_environment_nolock_wchar_t____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa542c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

