//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_convert_wcs_mbs_cp@D_WV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@I@Z
pub unsafe fn acrt_convert_wcs_mbs_cp_char__wchar_t__class__lambda_7c9dea7b4ca7285d2cdb541a38da6275___struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x160c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x176c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x176c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64i32____wchar_t_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_ctor_class___crt_stdio_output__stream_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____class___crt_cached_ptd_host____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x254c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_WAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x25c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x2608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x2b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char_write_string_impl(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z
pub unsafe fn acrt_stdio_char_traits_char_validate_stream_is_ansi_if_required(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x31b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z
pub unsafe fn acrt_stdio_parse_mode_plus(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x37e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x3c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x3dc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x3e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x3f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () {
    let address = crate::resolve(0x3f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x3f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x3f8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_string_input_adapter_char_unget(this: *mut crt_stdio_input_string_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x4390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x43b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_c_string_character_source_char_unget(this: *mut crt_strtox_c_string_character_source_char, p0: i8) -> () {
    let address = crate::resolve(0x440c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x4d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NDAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_char_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x5024);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char, i8, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_literal_character(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x58e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 {
    let address = crate::resolve(0x5b18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_string_input_adapter_char_get(this: *mut crt_stdio_input_string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x5b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x5b74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_advance(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x5c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_get(this: *mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x8ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x8fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_LocaleUpdate@@QEAA@QEAU__crt_locale_pointers@@@Z
pub unsafe fn LocaleUpdate_LocaleUpdate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xba70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xbc80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0xc15c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0xc230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xc3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xe9f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_c_string_character_source_wchar_t_unget(this: *mut crt_strtox_c_string_character_source_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x10080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1guard@?$cached@H@__crt_cached_ptd_host@@QEAA@XZ
pub unsafe fn crt_cached_ptd_host_cached_int__guard_guard(this: *mut crt_cached_ptd_host_cached_int__guard) -> () {
    let address = crate::resolve(0x10728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_cached_ptd_host_cached_int__guard) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0__crt_cached_ptd_host@@QEAA@QEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_cached_ptd_host_crt_cached_ptd_host(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1__crt_cached_ptd_host@@QEAA@XZ
pub unsafe fn crt_cached_ptd_host_crt_cached_ptd_host_2(this: *mut crt_cached_ptd_host) -> () {
    let address = crate::resolve(0x11e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_cached_ptd_host) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x13800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x13aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x14530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x146f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x149b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x14d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x15050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x15590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x15cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x15f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x1669c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x1669c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x16748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x16824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x1692c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x16a28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x16c24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x16de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x16fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x17250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x17350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x17460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x174d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x174d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x17634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x17880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x179d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ
pub unsafe fn crt_stdio_output_formatting_buffer_scratch_data_char(this: *mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x17b5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x17b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_crop_zeroes(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x17d88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x17eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x17f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x17f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x17f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x18550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x18810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x18810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x1889c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x18d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x19008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?update_locale_slow@__crt_cached_ptd_host@@AEAAXXZ
pub unsafe fn crt_cached_ptd_host_update_locale_slow(this: *mut crt_cached_ptd_host) -> () {
    let address = crate::resolve(0x19cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_cached_ptd_host) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?force_synchronize_per_thread_data@__crt_cached_ptd_host@@AEAAPEAU__acrt_ptd@@XZ
pub unsafe fn crt_cached_ptd_host_force_synchronize_per_thread_data(this: *mut crt_cached_ptd_host) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x19d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_cached_ptd_host) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x19e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x19f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int___char_const____char______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x1c0a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_elapsed_leap_years@H@@YAHH@Z
pub unsafe fn crt_time_elapsed_leap_years_int(p0: i32) -> i32 {
    let address = crate::resolve(0x1c474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@H@@YA_NH@Z
pub unsafe fn crt_time_is_leap_year_int(p0: i32) -> bool {
    let address = crate::resolve(0x1c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type_info_data____struct___type_info_node_____struct___std_type_info_data____struct___type_info_node____char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1c7e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_interlocked_read@J@@YAJPEDJ@Z
pub unsafe fn crt_interlocked_read_long(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x1cac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____void____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x1cbe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> f32 {
    let address = crate::resolve(0x1ccdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x1ce80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char________char________int_______struct__iobuf____char________char________int______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d7c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset(this: *mut crt_state_management_scoped_global_state_reset) -> () {
    let address = crate::resolve(0x1d894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management_scoped_global_state_reset) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node_____struct___type_info_node____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1d900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar_t____int___unsigned_long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1d964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1db08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double___double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x1dc78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double___double__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i16 {
    let address = crate::resolve(0x1dd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x1ddc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___unsigned_short_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1de54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int___unsigned_int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1df30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const____wchar_t_______wchar_t____wchar_t_const____wchar_t______wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e10c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset_2() -> () {
    let address = crate::resolve(0x1e178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?is_os_call@__crt_state_management@@YA_NXZ
pub unsafe fn crt_state_management_is_os_call(this: *mut crt_state_management) -> bool {
    let address = crate::resolve(0x1e1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e35c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> f64 {
    let address = crate::resolve(0x1e3a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t_____struct__onexit_table_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e568);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x1e5c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int___char_const____char______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x1e854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______char_const____char______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x1e8c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x1ed08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1ed64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double___double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> f64 {
    let address = crate::resolve(0x1ee44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1eea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int______cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1f544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f5dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____int____cdecl____void____struct__onexit_table_t____int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const____char_______char____char_const____char______char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1fa50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1faa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fcc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const_____char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fd40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___unsigned_short__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x1fda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float___float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> f32 {
    let address = crate::resolve(0x1fdf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x1fe40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> i32 {
    let address = crate::resolve(0x1fe90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ffb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?leave_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_leave_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x20000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?enter_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_enter_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x20020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const_____struct_tm____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x200cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____double___double__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x20218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x203b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x203dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2045c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____int___wchar_t_const____wchar_t_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x204b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____float___float__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x20628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x20694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struct__iobuf_____wchar_t____int__struct__iobuf____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20714);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___int__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x209ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_____struct__iobuf____int64_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____int___int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x20d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20f2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x20fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x211a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_const_____struct__iobuf____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int___unsigned_char_const____unsigned_int__unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x214f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_const____struct___std_exception_data_____struct___std_exception_data_const____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x215b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____double__int__char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__char_const_____int__char_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_long______cdecl____void___long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x217a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_mbs_to_wcs_cp@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@I@Z
pub unsafe fn acrt_mbs_to_wcs_cp_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x21d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ
pub unsafe fn acrt_get_utf8_acp_compatibility_codepage() -> u32 {
    let address = crate::resolve(0x21e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_f788ae46380686e8b737efdd8c720d07>@@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@AEBV<lambda_f788ae46380686e8b737efdd8c720d07>@@I@Z
pub unsafe fn acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_f788ae46380686e8b737efdd8c720d07___struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x21f18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_LocaleUpdate@@QEAA@XZ
pub unsafe fn LocaleUpdate_LocaleUpdate_2(this: *mut LocaleUpdate) -> () {
    let address = crate::resolve(0x24000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LocaleUpdate) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x25e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0x28304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x29880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x2994c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x2994c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_expandlocale_locale_name_cache@@QEAA@XZ
pub unsafe fn expandlocale_locale_name_cache_expandlocale_locale_name_cache(this: *mut expandlocale_locale_name_cache) -> () {
    let address = crate::resolve(0x29d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut expandlocale_locale_name_cache) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x29e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x29e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x2a8f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short___unsigned_short__unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> i32 {
    let address = crate::resolve(0x2a98c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x2aa08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z
pub unsafe fn crt_stdio_input_scanset_buffer_wchar_t_test(this: *const crt_stdio_input_scanset_buffer_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x2ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_buffer_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ
pub unsafe fn crt_stdio_input_scanset_storage_2_data(this: *const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2ab8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x2b47c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x2b54c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x2b860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____int64_t_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2b908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$_CallSETranslator@V__FrameHandler3@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@K1H@Z
pub unsafe fn CallSETranslator_class___FrameHandler3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void, p7: i32) -> i32 {
    let address = crate::resolve(0x43cac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$_CallSETranslator@V__FrameHandler4@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@K1H@Z
pub unsafe fn CallSETranslator_class___FrameHandler4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void, p7: i32) -> i32 {
    let address = crate::resolve(0x43d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?CatchTryBlock@__FrameHandler3@@SAPEBU_s_TryBlockMapEntry@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_CatchTryBlock(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x43d74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecutionInCatch@__FrameHandler3@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_ExecutionInCatch(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x43f04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecutionInCatch@__FrameHandler4@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z
pub unsafe fn FrameHandler4_ExecutionInCatch(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x43f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToEmptyState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z
pub unsafe fn FrameHandler4_FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43fac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEstablisherFrame@__FrameHandler3@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z
pub unsafe fn FrameHandler3_GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x43fe4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEstablisherFrame@__FrameHandler4@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@0@Z
pub unsafe fn FrameHandler4_GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x440bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnwindNestedFrames@__FrameHandler3@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEBU_s_FuncInfo@@HHPEBU_s_HandlerType@@PEAU_xDISPATCHER_CONTEXT@@E@Z
pub unsafe fn FrameHandler3_UnwindNestedFrames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: i32, p7: i32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: u8) -> () {
    let address = crate::resolve(0x44398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?UnwindNestedFrames@__FrameHandler4@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEAUFuncInfo4@FH4@@HHPEAUHandlerType4@5@PEAU_xDISPATCHER_CONTEXT@@E@Z
pub unsafe fn FrameHandler4_UnwindNestedFrames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: i32, p7: i32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: u8) -> () {
    let address = crate::resolve(0x444a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction0@@YAXQEAX0@Z
pub unsafe fn CallMemberFunction0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$TypeMatchHelper@V__FrameHandler3@@@@YAHPEBU_s_HandlerType@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z
pub unsafe fn TypeMatchHelper_class___FrameHandler3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$TypeMatchHelper@V__FrameHandler4@@@@YAHPEAUHandlerType4@FH4@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z
pub unsafe fn TypeMatchHelper_class___FrameHandler4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x465bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CxxCallCatchBlock@__FrameHandler3@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z
pub unsafe fn FrameHandler3_CxxCallCatchBlock(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CxxCallCatchBlock@__FrameHandler4@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z
pub unsafe fn FrameHandler4_CxxCallCatchBlock(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DecompHandler@HandlerMap4@FH4@@AEAAXXZ
pub unsafe fn FH4_HandlerMap4_DecompHandler(this: *mut FH4_HandlerMap4) -> () {
    let address = crate::resolve(0x472b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_HandlerMap4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_FrameUnwindToState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x47518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@H@Z
pub unsafe fn FrameHandler4_FrameUnwindToState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x476a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHandlerSearchState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetHandlerSearchState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x479a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadEntry@UWMap4@FH4@@AEAAXPEAPEAE@Z
pub unsafe fn FH4_UWMap4_ReadEntry(this: *mut FH4_UWMap4, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47bc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_UWMap4, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction1@@YAXQEAX00@Z
pub unsafe fn CallMemberFunction1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction2@@YAXQEAX00H@Z
pub unsafe fn CallMemberFunction2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x47c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?getStartStop@UWMap4@FH4@@QEAAXHHAEAViterator@12@0@Z
pub unsafe fn FH4_UWMap4_getStartStop(this: *mut FH4_UWMap4, p0: i32, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47c94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_UWMap4, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?getStateFromIterators@UWMap4@FH4@@SAHAEBViterator@12@H0H0@Z
pub unsafe fn FH4_UWMap4_getStateFromIterators(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$append@VDNameNode@@@DName@@AEAAXPEBVDNameNode@@@Z
pub unsafe fn DName_append_class_DNameNode(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x491f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$append@VDNameStatusNode@@@DName@@AEAAXPEBVDNameStatusNode@@@Z
pub unsafe fn DName_append_class_DNameStatusNode(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$append@VcharNode@@@DName@@AEAAXPEBVcharNode@@@Z
pub unsafe fn DName_append_class_charNode(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x492c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$append@VpcharNode@@@DName@@AEAAXPEBVpcharNode@@@Z
pub unsafe fn DName_append_class_pcharNode(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$doPchar@$00@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar_1(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x49398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$doPchar@$01@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar_2(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x49440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$doPchar@$0A@@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar_0(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x49440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEAPEBDD@Z
pub unsafe fn DName_DName(p0: *mut ::core::ffi::c_void, p1: i8) -> () {
    let address = crate::resolve(0x494e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEBUStringLiteral@@@Z
pub unsafe fn DName_DName_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x495a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEAV0@@Z
pub unsafe fn DName_DName_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x495d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@AEBUStringLiteral@@@Z
pub unsafe fn DName_operator(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49928);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@AEBV0@@Z
pub unsafe fn DName_operator_2(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x499ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@D@Z
pub unsafe fn DName_operator_3(this: *mut DName, p0: i8) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, i8) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z
pub unsafe fn Replicator_operator(this: *mut Replicator, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49adc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Replicator, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?doPchar@DName@@AEAAXD@Z
pub unsafe fn DName_doPchar(this: *mut DName, p0: i8) -> () {
    let address = crate::resolve(0x4a9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@DNameStatusNode@@UEBADXZ
pub unsafe fn DNameStatusNode_getLastChar(this: *const DNameStatusNode) -> i8 {
    let address = crate::resolve(0x4d2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@charNode@@UEBADXZ
pub unsafe fn charNode_getLastChar(this: *const charNode) -> i8 {
    let address = crate::resolve(0x4d300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pDNameNode@@UEBADXZ
pub unsafe fn pDNameNode_getLastChar(this: *const pDNameNode) -> i8 {
    let address = crate::resolve(0x4d310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pairNode@@UEBADXZ
pub unsafe fn pairNode_getLastChar(this: *const pairNode) -> i8 {
    let address = crate::resolve(0x4d350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pcharNode@@UEBADXZ
pub unsafe fn pcharNode_getLastChar(this: *const pcharNode) -> i8 {
    let address = crate::resolve(0x4d3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getNumberOfDimensions@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getNumberOfDimensions() -> i32 {
    let address = crate::resolve(0x4d5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DName@@QEBAPEADPEADH@Z
pub unsafe fn DName_getString(this: *const DName, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ed88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DName, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z
pub unsafe fn DNameStatusNode_getString(this: *const DNameStatusNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ee40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@charNode@@UEBAPEADPEAD0@Z
pub unsafe fn charNode_getString(this: *const charNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ee90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pDNameNode@@UEBAPEADPEAD0@Z
pub unsafe fn pDNameNode_getString(this: *const pDNameNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4eeb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pairNode@@UEBAPEADPEAD0@Z
pub unsafe fn pairNode_getString(this: *const pairNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4eef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pcharNode@@UEBAPEADPEAD0@Z
pub unsafe fn pcharNode_getString(this: *const pcharNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4ef60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getTypeEncoding@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getTypeEncoding() -> i32 {
    let address = crate::resolve(0x4fb5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z
pub unsafe fn UnDecorator_getUndecoratedName(this: *mut UnDecorator, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4fefc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UnDecorator, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?length@DNameStatusNode@@UEBAHXZ
pub unsafe fn DNameStatusNode_length(this: *const DNameStatusNode) -> i32 {
    let address = crate::resolve(0x508c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@charNode@@UEBAHXZ
pub unsafe fn charNode_length(this: *const charNode) -> i32 {
    let address = crate::resolve(0x508d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pDNameNode@@UEBAHXZ
pub unsafe fn pDNameNode_length(this: *const pDNameNode) -> i32 {
    let address = crate::resolve(0x508e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pairNode@@UEBAHXZ
pub unsafe fn pairNode_length(this: *const pairNode) -> i32 {
    let address = crate::resolve(0x50920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pcharNode@@UEBAHXZ
pub unsafe fn pcharNode_length(this: *const pcharNode) -> i32 {
    let address = crate::resolve(0x50990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?raw_length@DNameStatusNode@@UEBAHXZ
pub unsafe fn DNameStatusNode_raw_length(this: *const DNameStatusNode) -> i32 {
    let address = crate::resolve(0x50ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?raw_length@charNode@@UEBAHXZ
pub unsafe fn charNode_raw_length(this: *const charNode) -> i32 {
    let address = crate::resolve(0x50ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?raw_length@pDNameNode@@UEBAHXZ
pub unsafe fn pDNameNode_raw_length(this: *const pDNameNode) -> i32 {
    let address = crate::resolve(0x50ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?raw_length@pairNode@@UEBAHXZ
pub unsafe fn pairNode_raw_length(this: *const pairNode) -> i32 {
    let address = crate::resolve(0x50af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?raw_length@pcharNode@@UEBAHXZ
pub unsafe fn pcharNode_raw_length(this: *const pcharNode) -> i32 {
    let address = crate::resolve(0x50b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetCurrentState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x521ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnwindTryBlock@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5221c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetState@__FrameHandler3@@SAXPEA_KPEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_SetState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x5224c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetUnwindTryBlock@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_SetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x52260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?StateFromControlPc@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn FrameHandler3_StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x522a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StateFromControlPc@__FrameHandler4@@SAHPEAUFuncInfo4@FH4@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn FrameHandler4_StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x522b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x530b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x530b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x530dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_74a2d8e426d717992967bf549d0b1d46>@@QEBA@XZ
pub unsafe fn lambda_74a2d8e426d717992967bf549d0b1d46_operator(this: *const lambda_74a2d8e426d717992967bf549d0b1d46) -> () {
    let address = crate::resolve(0x531ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_74a2d8e426d717992967bf549d0b1d46) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_b2e4b863da30a29f1a9fc7ecc6d00735>@@QEBA@XZ
pub unsafe fn lambda_b2e4b863da30a29f1a9fc7ecc6d00735_operator(this: *const lambda_b2e4b863da30a29f1a9fc7ecc6d00735) -> () {
    let address = crate::resolve(0x531ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_b2e4b863da30a29f1a9fc7ecc6d00735) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_c728f12739a3597330a783bb0930d4cc>@@QEBA@XZ
pub unsafe fn lambda_c728f12739a3597330a783bb0930d4cc_operator(this: *const lambda_c728f12739a3597330a783bb0930d4cc) -> () {
    let address = crate::resolve(0x531ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_c728f12739a3597330a783bb0930d4cc) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_85175643e3245fab8ee1d5c9ffbed652>@@QEBA@XZ
pub unsafe fn lambda_85175643e3245fab8ee1d5c9ffbed652_operator(this: *const lambda_85175643e3245fab8ee1d5c9ffbed652) -> () {
    let address = crate::resolve(0x53228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_85175643e3245fab8ee1d5c9ffbed652) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_a4d13f8896d4166bcf1a62c02ca9256c>@@QEBA@XZ
pub unsafe fn lambda_a4d13f8896d4166bcf1a62c02ca9256c_operator(this: *const lambda_a4d13f8896d4166bcf1a62c02ca9256c) -> () {
    let address = crate::resolve(0x53228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_a4d13f8896d4166bcf1a62c02ca9256c) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6>@@QEBA@XZ
pub unsafe fn lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6_operator(this: *const lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6) -> () {
    let address = crate::resolve(0x53228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_1232a416a9149be513dc40db5f8b835d>@@QEBA@XZ
pub unsafe fn lambda_1232a416a9149be513dc40db5f8b835d_operator(this: *const lambda_1232a416a9149be513dc40db5f8b835d) -> () {
    let address = crate::resolve(0x53c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_1232a416a9149be513dc40db5f8b835d) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_156378f40168adef48d7ddfcff3a1264>@@QEBA@XZ
pub unsafe fn lambda_156378f40168adef48d7ddfcff3a1264_operator(this: *const lambda_156378f40168adef48d7ddfcff3a1264) -> () {
    let address = crate::resolve(0x53c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_156378f40168adef48d7ddfcff3a1264) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_987679f592fad43c4bd3fe4c5bcc8c0e>@@QEBA@XZ
pub unsafe fn lambda_987679f592fad43c4bd3fe4c5bcc8c0e_operator(this: *const lambda_987679f592fad43c4bd3fe4c5bcc8c0e) -> () {
    let address = crate::resolve(0x53c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_987679f592fad43c4bd3fe4c5bcc8c0e) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_1db4d925c2db10274e92824f631ccf5d>@@QEBA@XZ
pub unsafe fn lambda_1db4d925c2db10274e92824f631ccf5d_operator(this: *const lambda_1db4d925c2db10274e92824f631ccf5d) -> () {
    let address = crate::resolve(0x53c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_1db4d925c2db10274e92824f631ccf5d) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_bdd123a27a08a14f93fbf44b617d0736>@@QEBA@XZ
pub unsafe fn lambda_bdd123a27a08a14f93fbf44b617d0736_operator(this: *const lambda_bdd123a27a08a14f93fbf44b617d0736) -> () {
    let address = crate::resolve(0x53c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_bdd123a27a08a14f93fbf44b617d0736) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_ee7c83d9f0cd4f1299194e0a8d424b67>@@QEBA@XZ
pub unsafe fn lambda_ee7c83d9f0cd4f1299194e0a8d424b67_operator(this: *const lambda_ee7c83d9f0cd4f1299194e0a8d424b67) -> () {
    let address = crate::resolve(0x53c9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_ee7c83d9f0cd4f1299194e0a8d424b67) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_283d5cd4935f5253d095a945c5771a1b>@@QEBA@XZ
pub unsafe fn lambda_283d5cd4935f5253d095a945c5771a1b_operator(this: *const lambda_283d5cd4935f5253d095a945c5771a1b) -> () {
    let address = crate::resolve(0x53ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_283d5cd4935f5253d095a945c5771a1b) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_a9f975f7e8316be0241b8392d74a98d8>@@QEBA@XZ
pub unsafe fn lambda_a9f975f7e8316be0241b8392d74a98d8_operator(this: *const lambda_a9f975f7e8316be0241b8392d74a98d8) -> () {
    let address = crate::resolve(0x53ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_a9f975f7e8316be0241b8392d74a98d8) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_ab71cf08e5e7ad30a15505f224e9f7a9>@@QEBA@XZ
pub unsafe fn lambda_ab71cf08e5e7ad30a15505f224e9f7a9_operator(this: *const lambda_ab71cf08e5e7ad30a15505f224e9f7a9) -> () {
    let address = crate::resolve(0x53ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_ab71cf08e5e7ad30a15505f224e9f7a9) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_2869a9057330eafa474e853b0696fc23>@@QEBA@XZ
pub unsafe fn lambda_2869a9057330eafa474e853b0696fc23_operator(this: *const lambda_2869a9057330eafa474e853b0696fc23) -> () {
    let address = crate::resolve(0x53d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_2869a9057330eafa474e853b0696fc23) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_3fab6266ebbbb6a80db50646f7fd7b75>@@QEBA@XZ
pub unsafe fn lambda_3fab6266ebbbb6a80db50646f7fd7b75_operator(this: *const lambda_3fab6266ebbbb6a80db50646f7fd7b75) -> () {
    let address = crate::resolve(0x53d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_3fab6266ebbbb6a80db50646f7fd7b75) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_6c6d19daa7c7d45df7f17119b7c25976>@@QEBA@XZ
pub unsafe fn lambda_6c6d19daa7c7d45df7f17119b7c25976_operator(this: *const lambda_6c6d19daa7c7d45df7f17119b7c25976) -> () {
    let address = crate::resolve(0x53d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_6c6d19daa7c7d45df7f17119b7c25976) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$output_adapter_common@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@QEBAXDQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char_write_character(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5411c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, i8, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$output_adapter_common@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@QEBAX_WQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x54148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_010354a0ba624beda16b647d91afbe6e>@@QEBA@XZ
pub unsafe fn lambda_010354a0ba624beda16b647d91afbe6e_operator(this: *const lambda_010354a0ba624beda16b647d91afbe6e) -> () {
    let address = crate::resolve(0x54178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_010354a0ba624beda16b647d91afbe6e) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_0557a7c4a8c11f342041f9093932102f>@@QEBA@XZ
pub unsafe fn lambda_0557a7c4a8c11f342041f9093932102f_operator(this: *const lambda_0557a7c4a8c11f342041f9093932102f) -> () {
    let address = crate::resolve(0x54178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_0557a7c4a8c11f342041f9093932102f) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_51fe386bff0e7ee6313a78db88c8dbac>@@QEBA@XZ
pub unsafe fn lambda_51fe386bff0e7ee6313a78db88c8dbac_operator(this: *const lambda_51fe386bff0e7ee6313a78db88c8dbac) -> () {
    let address = crate::resolve(0x54178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_51fe386bff0e7ee6313a78db88c8dbac) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_4f1e3768719ab1dcfe496ac0e231901d>@@QEBA@XZ
pub unsafe fn lambda_4f1e3768719ab1dcfe496ac0e231901d_operator(this: *const lambda_4f1e3768719ab1dcfe496ac0e231901d) -> () {
    let address = crate::resolve(0x541c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_4f1e3768719ab1dcfe496ac0e231901d) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_941c4bf3aea7f041a92a83121c3e0f82>@@QEBA@XZ
pub unsafe fn lambda_941c4bf3aea7f041a92a83121c3e0f82_operator(this: *const lambda_941c4bf3aea7f041a92a83121c3e0f82) -> () {
    let address = crate::resolve(0x541c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_941c4bf3aea7f041a92a83121c3e0f82) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_a100d704ae63dafb338e20f72ea9fde9>@@QEBA@XZ
pub unsafe fn lambda_a100d704ae63dafb338e20f72ea9fde9_operator(this: *const lambda_a100d704ae63dafb338e20f72ea9fde9) -> () {
    let address = crate::resolve(0x541c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_a100d704ae63dafb338e20f72ea9fde9) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_17b8e77e04f0039ff1429d79b8271fa1>@@QEBA@PEA_WK@Z
pub unsafe fn lambda_17b8e77e04f0039ff1429d79b8271fa1_operator(this: *const lambda_17b8e77e04f0039ff1429d79b8271fa1, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x54318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_17b8e77e04f0039ff1429d79b8271fa1, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_1a60cddbd8640ed4c95e91b82cd9827b>@@QEBA@PEA_WK@Z
pub unsafe fn lambda_1a60cddbd8640ed4c95e91b82cd9827b_operator(this: *const lambda_1a60cddbd8640ed4c95e91b82cd9827b, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x54318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_1a60cddbd8640ed4c95e91b82cd9827b, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_70821863356a07dc63cd205fc1ee57ea>@@QEBA@PEA_WK@Z
pub unsafe fn lambda_70821863356a07dc63cd205fc1ee57ea_operator(this: *const lambda_70821863356a07dc63cd205fc1ee57ea, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x54318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_70821863356a07dc63cd205fc1ee57ea, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??R<lambda_31b6d45744ab507ef0f4bc45493ab729>@@QEBA@PEA_WK@Z
pub unsafe fn lambda_31b6d45744ab507ef0f4bc45493ab729_operator(this: *const lambda_31b6d45744ab507ef0f4bc45493ab729, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x55068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const lambda_31b6d45744ab507ef0f4bc45493ab729, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float___float__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i16 {
    let address = crate::resolve(0x58ada);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x58b26);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const_____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58c1a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int___long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x58c5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ
pub unsafe fn crt_strtox_floating_point_value_as_float(this: *const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x590c6);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get_flags@__crt_stdio_stream@@QEBAJXZ
pub unsafe fn crt_stdio_stream_get_flags(this: *const crt_stdio_stream) -> i32 {
    let address = crate::resolve(0x5968c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_stream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?lowio_handle@__crt_stdio_stream@@QEBAHXZ
pub unsafe fn crt_stdio_stream_lowio_handle(this: *const crt_stdio_stream) -> i32 {
    let address = crate::resolve(0x5970c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_stream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59a02);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x59b2e);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x59b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x59b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_ctor_class___crt_stdio_output__string_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____class___crt_cached_ptd_host____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59baa);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x59df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x59df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x59df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x59df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x59f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_validate(this: *const crt_stdio_output_string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_validate(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x59fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_string_impl(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a286);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_time_is_day_valid@@YA_NHHH@Z
pub unsafe fn crt_time_is_day_valid(p0: i32, p1: i32, p2: i32) -> bool {
    let address = crate::resolve(0x5b012);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, i32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____double_____short____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x64340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____long_double_____short____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x64394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x643e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x6442c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x64480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____float__long___float____float__long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: f32, p3: i32) -> i16 {
    let address = crate::resolve(0x644d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, f32, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x64534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x64578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x645cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x6461c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____short___long_double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x64660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____long___long_double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x646b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct___crt_locale_pointers_____unsigned_short__struct___crt_locale_pointers____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x64768);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct__iobuf_____unsigned_short__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x647d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__iobuf_____wchar_t__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x647d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> u16 {
    let address = crate::resolve(0x64840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf_____struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x64880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x648dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x6492c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32) -> i32 {
    let address = crate::resolve(0x64988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct___crt_locale_pointers_____unsigned_char__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x649d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short__struct___crt_locale_pointers_____unsigned_short__unsigned_short__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x64a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_locale_pointers_____int__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x64b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64b9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_pointers_____int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32____int__struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64____int__struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64cf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____int__struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____int__struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___int__void____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x64e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_int___int__void_const____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x64e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x64f44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64f9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x65004);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCEPTION_POINTERS_____unsigned_long__struct__EXCEPTION_POINTERS____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x650a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float___float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x65110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> i32 {
    let address = crate::resolve(0x6516c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> i32 {
    let address = crate::resolve(0x651c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x65628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___crt_locale_pointers_____char____wchar_t__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int___int____unsigned_int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> i32 {
    let address = crate::resolve(0x65b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__int__int___int____char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x65c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int__int__int___int____wchar_t_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x65ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_int__unsigned_int___unsigned_int____unsigned_int__unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> i32 {
    let address = crate::resolve(0x65d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65df4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char_const_____char______uint64_t____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65ed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const_____struct__iobuf______char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65f14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const____struct__iobuf_____struct__iobuf______char_const____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65f74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const_____struct__iobuf______wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x65fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf_____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6609c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wchar_t_const_____wchar_t______uint64_t____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x660dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____struct__LDOUBLE____char____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6629c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char____struct___crt_locale_pointers_____struct__LDOUBLE____char____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x662ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6634c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6638c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int___struct__iobuf____long__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x663cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int___struct__timespec32___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x664ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int___struct__timespec64___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x664fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____struct_tm____long_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6654c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____struct___crt_locale_pointers_____char_const____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x66efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int___char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32) -> i32 {
    let address = crate::resolve(0x66f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int__int____int___char_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x66fcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67044);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf32____char_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf64____char_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x670e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32____char_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67184);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32i64____char_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x671d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64____char_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64i32____char_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wchar_t_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x6764c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int__int__int____int___wchar_t_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x676b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf32____wchar_t_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf64____wchar_t_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x677d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__iobuf_____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32____wchar_t_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32i64____wchar_t_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x678c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64____wchar_t_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x67e38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x67e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x67edc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct__diskfree_t_____unsigned_int__struct__diskfree_t____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x67f44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____struct_tm____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x67f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsigned_int___struct_tm____unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x67fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const_____unsigned_char_const____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x68024);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x68064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int___int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x680b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x6810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x681c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6827c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x682e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x683e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x68448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x684ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x684e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___float__unsigned_int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: u32) -> f32 {
    let address = crate::resolve(0x68554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, u32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x685a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__float___float__float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: f32) -> f32 {
    let address = crate::resolve(0x68614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____float__float__int____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x68684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x68744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int___float__float_const____int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void, p3: i32) -> f32 {
    let address = crate::resolve(0x68798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x687fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char_______char_const____char______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x68848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x688a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x68910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x6896c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: f64) -> f64 {
    let address = crate::resolve(0x68a48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> f64 {
    let address = crate::resolve(0x68ab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x68b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___double__unsigned_int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: u32) -> f64 {
    let address = crate::resolve(0x68b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, u32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x68bcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__double___double__double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: f64) -> f64 {
    let address = crate::resolve(0x68c38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__int_____double__double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_____double__double____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_const____int___double__double_const____int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void, p3: i32) -> f64 {
    let address = crate::resolve(0x68e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x68fa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int___int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x694e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____int___unsigned_long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6959c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int_____double__int__int____int____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x695fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6967c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_____unsigned_char____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6967c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x696d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iobuf_____char____int__struct__iobuf____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_locale_pointers_____char____struct___crt_locale_pointers____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____struct___crt_locale_pointers_____unsigned_char____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____char____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x697f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____struct_tm_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int___unsigned_char____unsigned_int__unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int__struct___crt_locale_pointers_____unsigned_char____unsigned_int__struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char_______unsigned_char____unsigned_char_const____unsigned_char______unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69c14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char__________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__wchar_t_const_____int__wchar_t_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_____int__char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_const_____int__wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const_____char_const____char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____int___char_const____char_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a28c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____struct__iobuf_____char_const____char_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____struct__iobuf_____wchar_t_const____wchar_t_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a354);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a508);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const_____int__wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___crt_locale_pointers_____wchar_t____struct___crt_locale_pointers____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const_____wchar_t____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a82c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t___wchar_t____wchar_t__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a98c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____struct_tm_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int64_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aa14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6ab20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int__struct___crt_locale_pointers_____unsigned_char_const____unsigned_int__struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6aba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x6ac20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x6ac6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char____char____int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x6acac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_const____char_const____char_const_____char____char_const____char_const____char_const____char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6ad08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6ad74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6adc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointers_____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6ae1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6ae60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6aea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char_____struct__iobuf____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6aee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const_____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6af34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const____char_____char_const____char_const____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6afa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char____char____char_____char_const____char____char____char____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6affc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_const____wchar_t_____wchar_t_const____wchar_t_const____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b0c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t_____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_sopen@@YAHQEBDHHH@Z
pub unsafe fn sopen(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x6ca30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?as_double@floating_point_value@__crt_strtox@@QEBAAEANXZ
pub unsafe fn crt_strtox_floating_point_value_as_double(this: *const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x73e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_floating_point_value) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_infinity(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x73e6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_zero(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x73ebc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_interlocked_read_32@@YAHPEDH@Z
pub unsafe fn crt_interlocked_read_32(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a598);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$__crt_unique_heap_ptr@U__crt_locale_pointers@@U__crt_internal_free_policy@@@@QEBAPEAU__crt_locale_pointers@@XZ
pub unsafe fn crt_unique_heap_ptr_struct___crt_locale_pointers__struct___crt_internal_free_policy_get(this: *const crt_unique_heap_ptr_struct___crt_locale_pointers__struct___crt_internal_free_policy) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d4c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_unique_heap_ptr_struct___crt_locale_pointers__struct___crt_internal_free_policy) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@I@Z
pub unsafe fn acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_d8593a27d1aa8c02be35c86a17d324c4___struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x7f728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_wcs_to_mbs_cp@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@I@Z
pub unsafe fn acrt_wcs_to_mbs_cp_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x7f818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x86790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x8680c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x86888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x86904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x86980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x869fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x86a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x86af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x87440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x87480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x874c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x87504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x87544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x87584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () {
    let address = crate::resolve(0x875c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x875c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () {
    let address = crate::resolve(0x875c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x875c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAA@XZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x875e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_advance(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x87604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 {
    let address = crate::resolve(0x87798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x877d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_char_get(this: *mut crt_stdio_input_stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x87814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_get(this: *mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x8783c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x87908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x879c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x87a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x87b7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x87c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x87d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x87e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_state(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x87e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x87f1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x88068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x880c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x88114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x883a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x88540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x8857c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_char_unget(this: *mut crt_stdio_input_stream_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x885bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x885e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_validate(this: *const crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x8860c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x890b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x890b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x890b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x892d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x892d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x892d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x894f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x894f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x894f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x895a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x895a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x895a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89704);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x897b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x897b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x897b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x899c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x899c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_char____char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x899c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string____struct__private__bool___cdecl___crt_stdio_output__output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_______type_case_Z_void_____2___ansi_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_void____void(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x89f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8a0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x8a19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x8a19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x8a19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x8a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x8a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x8a1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a1f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8a690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8a9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8acd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8acd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8acd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8ae7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8ae7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8ae7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8b008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8b008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: bool) -> bool {
    let address = crate::resolve(0x8b008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b1b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b1b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b1b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b1b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: bool) -> bool {
    let address = crate::resolve(0x8b348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__8(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b5fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__10(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int__16(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> () {
    let address = crate::resolve(0x8b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_force_decimal_point(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8c050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c2fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8c388);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x8c414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x8c770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x8cb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x8cfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x8d258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x8d5a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8d910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8daa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8dc30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8ddc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8df50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8df50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8e104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8e2b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8e46c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8e85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8ec60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8f040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8f040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8f470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8f8b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fdf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fdf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fdf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fdf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fdf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fe6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fe6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8fe6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8fef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x900bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x900bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x900bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x904f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x904f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x904f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x90774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x90774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x90774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x90934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x90af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x90d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s_compute_narrow_string_length(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: i32, p1: u16) -> i32 {
    let address = crate::resolve(0x90de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, i32, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x90e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x90e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x90e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x90f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x91070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x91070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x91070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x91178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x91178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x91178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x912e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x912e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x912e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_string(this: *const crt_stdio_output_string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x91424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x914cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z
pub unsafe fn crt_stdio_path_requires_backslash(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x926d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z
pub unsafe fn crt_stdio_path_requires_backslash_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x92724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0xa6314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0xa663c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0xa6a04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xa6d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xa6fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xa72d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa7544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa7544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa76d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa7864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa7864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa7a18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa7bcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa7bcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0xa8064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa8514);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa8514);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xa8948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0xab578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xab5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0xab670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xab6ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xabd68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xabda8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xabde8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0xabe28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_console_input_adapter_wchar_t_get(this: *mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0xabe68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 {
    let address = crate::resolve(0xabe90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0xabed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 {
    let address = crate::resolve(0xabfb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xac0c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0xac174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xac274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xac374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xac444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0xac514);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xac584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0xac6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xac72c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0xac780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0xac7c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_0952d770c47a5af503e0a56aa8beec95>@@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEBV<lambda_0952d770c47a5af503e0a56aa8beec95>@@I@Z
pub unsafe fn acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_0952d770c47a5af503e0a56aa8beec95___struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xb042c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb051c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb0698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xb0914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@J@@YA_NJ@Z
pub unsafe fn crt_time_is_leap_year_long(p0: i32) -> bool {
    let address = crate::resolve(0xb67a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z
pub unsafe fn crt_char_traits_char_set_variable_in_environment_nolock_char____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb8760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z
pub unsafe fn crt_char_traits_wchar_t_set_variable_in_environment_nolock_wchar_t____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb8770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xc2118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

