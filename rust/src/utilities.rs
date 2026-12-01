//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char_______char_const____char______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x18f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_const_____struct__iobuf____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int______cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_long______cdecl____void___long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_char__________cdecl____void___char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___unsigned_short_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@H@@YA_NH@Z
pub unsafe fn crt_time_is_leap_year_int(p0: i32) -> bool {
    let address = crate::resolve(0x35b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_elapsed_leap_years@H@@YAHH@Z
pub unsafe fn crt_time_elapsed_leap_years_int(p0: i32) -> i32 {
    let address = crate::resolve(0x3610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_interlocked_read@J@@YAJPEDJ@Z
pub unsafe fn crt_interlocked_read_long(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x3dc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x3f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x436c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x45e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x4720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x48a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ
pub unsafe fn crt_stdio_output_formatting_buffer_scratch_data_char(this: *mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_formatting_buffer) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x4afc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_crop_zeroes(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x5584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x5614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_string_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x5874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_string_input_adapter_wchar_t_get(this: *mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x7878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x8220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_c_string_character_source_char_unget(this: *mut crt_strtox_c_string_character_source_char, p0: i8) -> () {
    let address = crate::resolve(0x86c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x86e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_character(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: u16, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x8818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, u16, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x9220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_advance(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x9370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_conversion_specifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x9650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0x9738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x97d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0_LocaleUpdate@@QEAA@QEAU__crt_locale_pointers@@@Z
pub unsafe fn LocaleUpdate_LocaleUpdate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0xb7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xba10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xe3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0xf070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0xf220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x10cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x10fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x11a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x11c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x121dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_c_string_character_source_wchar_t_unget(this: *mut crt_strtox_c_string_character_source_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x123c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_c_string_character_source_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x123e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x123e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x12524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x12c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_character(this: *const crt_stdio_output_string_output_adapter_char, p0: i8, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x13b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, i8, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x13b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x13ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x13efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x13f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x14064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node_____struct___type_info_node____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x14150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t_____struct__onexit_table_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int___unsigned_int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float___float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> f32 {
    let address = crate::resolve(0x14738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double___double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> f64 {
    let address = crate::resolve(0x14738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset() -> () {
    let address = crate::resolve(0x14798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const____wchar_t_______wchar_t____wchar_t_const____wchar_t______wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x147dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> f32 {
    let address = crate::resolve(0x148cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> f64 {
    let address = crate::resolve(0x148cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int___char_const____char______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x14dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x14f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15034);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int___wchar_t_const____wchar_t______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x15134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______char_const____char______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x15264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____int64_t_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x157bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const____char_______char____char_const____char______char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x158c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> i32 {
    let address = crate::resolve(0x15938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15998);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x159f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x159f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const_____struct_tm____int64_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15a88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15a88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____int____cdecl____void____struct__onexit_table_t____int____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const_____char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___unsigned_short__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x15df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x15e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?leave_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_leave_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x15f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?enter_os_call@__crt_state_management@@YAXXZ
pub unsafe fn crt_state_management_enter_os_call(this: *mut crt_state_management) -> () {
    let address = crate::resolve(0x15fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?is_os_call@__crt_state_management@@YA_NXZ
pub unsafe fn crt_state_management_is_os_call(this: *mut crt_state_management) -> bool {
    let address = crate::resolve(0x16044);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double___double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x16888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____float___float__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x16888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____double___double__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i32 {
    let address = crate::resolve(0x16888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char________char________int_______struct__iobuf____char________char________int______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x16e64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x16f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type_info_data____struct___type_info_node_____struct___std_type_info_data____struct___type_info_node____char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x17574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____void____cdecl____void___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int___char_const____char______int__unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> u32 {
    let address = crate::resolve(0x18960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_ND@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_char_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x1a3cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x1a49c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z
pub unsafe fn acrt_stdio_parse_mode_plus(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1a9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x1a9e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_W@Z
pub unsafe fn crt_stdio_output_stream_output_adapter_wchar_t_write_character_without_count_update(this: *const crt_stdio_output_stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x1abe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_string_impl(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1acb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z
pub unsafe fn acrt_stdio_char_traits_char_validate_stream_is_ansi_if_required(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b0cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_stream_output_adapter_char_validate(this: *const crt_stdio_output_stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x1b134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char_ctor_class___crt_stdio_output__stream_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char_ctor_class___crt_stdio_output__string_output_adapter_char__const____uint64_t_const____char_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1b4ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@__crt_deferred_errno_cache@@QEAAAEAHXZ
pub unsafe fn crt_deferred_errno_cache_get(this: *mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1b564);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_deferred_errno_cache) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x1b6ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x1b724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1b904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_ctor_class___crt_stdio_output__stream_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ba80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z
pub unsafe fn crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_ctor_class___crt_stdio_output__string_output_adapter_wchar_t__const____uint64_t_const____wchar_t_const___const____struct___crt_locale_pointers___const____char___const(this: *mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ba80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char_write_string_impl(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bbe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x1bc68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x1bcec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1bec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x1fd08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2037c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_char_write_string(this: *const crt_stdio_output_string_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x20664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () {
    let address = crate::resolve(0x20c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x20c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> () {
    let address = crate::resolve(0x20dc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x20df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x20ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x21780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x217f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____int___wchar_t_const____wchar_t_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x21a54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ
pub unsafe fn acrt_get_utf8_acp_compatibility_codepage() -> u32 {
    let address = crate::resolve(0x221b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> u32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x224d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x22664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () {
    let address = crate::resolve(0x22664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2268c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x22830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x22a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double___double__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64) -> i16 {
    let address = crate::resolve(0x22ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_____struct__iobuf____int64_t____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22de4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1_expandlocale_locale_name_cache@@QEAA@XZ
pub unsafe fn expandlocale_locale_name_cache_expandlocale_locale_name_cache(this: *mut expandlocale_locale_name_cache) -> () {
    let address = crate::resolve(0x23240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut expandlocale_locale_name_cache) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x236a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____int___int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x23754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_data_const____struct___std_exception_data_____struct___std_exception_data_const____struct___std_exception_data____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x23c94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____double__int__char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x23ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__char_const_____int__char_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x23dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short___unsigned_short__unsigned_short__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> i32 {
    let address = crate::resolve(0x23fac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x241ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_literal_character(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x24448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x244b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_advance(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x24584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x2470c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x2482c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_string_input_adapter_char_unget(this: *mut crt_stdio_input_string_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x24884);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 {
    let address = crate::resolve(0x24a24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_string_input_adapter_char_get(this: *mut crt_stdio_input_string_input_adapter_char) -> i32 {
    let address = crate::resolve(0x24a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_string_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x24a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x24aac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_length_modifier(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x24ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_optional_field_width(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x24b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$_CallSETranslator@V__FrameHandler3@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@K1@Z
pub unsafe fn CallSETranslator_class___FrameHandler3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cbf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$_CallSETranslator@V__FrameHandler4@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@K1@Z
pub unsafe fn CallSETranslator_class___FrameHandler4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cc48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?CatchTryBlock@__FrameHandler3@@SAPEBU_s_TryBlockMapEntry@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_CatchTryBlock(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecutionInCatch@__FrameHandler3@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_ExecutionInCatch(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3ce24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExecutionInCatch@__FrameHandler4@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z
pub unsafe fn FrameHandler4_ExecutionInCatch(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x3ce54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ce60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToEmptyState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z
pub unsafe fn FrameHandler4_FrameUnwindToEmptyState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEstablisherFrame@__FrameHandler3@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z
pub unsafe fn FrameHandler3_GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cf04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEstablisherFrame@__FrameHandler4@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@0@Z
pub unsafe fn FrameHandler4_GetEstablisherFrame(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3cfd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnwindNestedFrames@__FrameHandler3@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEBU_s_FuncInfo@@HHPEBU_s_HandlerType@@PEAU_xDISPATCHER_CONTEXT@@E@Z
pub unsafe fn FrameHandler3_UnwindNestedFrames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: i32, p7: i32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: u8) -> () {
    let address = crate::resolve(0x3d2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// Method | PDB Internal | ABI __cdecl | ?UnwindNestedFrames@__FrameHandler4@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEAUFuncInfo4@FH4@@HHPEAUHandlerType4@5@PEAU_xDISPATCHER_CONTEXT@@E@Z
pub unsafe fn FrameHandler4_UnwindNestedFrames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: i32, p7: i32, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void, p10: u8) -> () {
    let address = crate::resolve(0x3d3c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction0@@YAXQEAX0@Z
pub unsafe fn CallMemberFunction0(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3dab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$TypeMatchHelper@V__FrameHandler3@@@@YAHPEBU_s_HandlerType@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z
pub unsafe fn TypeMatchHelper_class___FrameHandler3(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f38c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$TypeMatchHelper@V__FrameHandler4@@@@YAHPEAUHandlerType4@FH4@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z
pub unsafe fn TypeMatchHelper_class___FrameHandler4(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f4d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CxxCallCatchBlock@__FrameHandler3@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z
pub unsafe fn FrameHandler3_CxxCallCatchBlock(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3fd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CxxCallCatchBlock@__FrameHandler4@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z
pub unsafe fn FrameHandler4_CxxCallCatchBlock(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3ff70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DecompHandler@HandlerMap4@FH4@@AEAAXXZ
pub unsafe fn FH4_HandlerMap4_DecompHandler(this: *mut FH4_HandlerMap4) -> () {
    let address = crate::resolve(0x401c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_HandlerMap4) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_FrameUnwindToState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x40420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?FrameUnwindToState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@H@Z
pub unsafe fn FrameHandler4_FrameUnwindToState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x405b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHandlerSearchState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetHandlerSearchState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadEntry@UWMap4@FH4@@AEAAXPEAPEAE@Z
pub unsafe fn FH4_UWMap4_ReadEntry(this: *mut FH4_UWMap4, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x40aa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_UWMap4, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction1@@YAXQEAX00@Z
pub unsafe fn CallMemberFunction1(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x40b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_CallMemberFunction2@@YAXQEAX00H@Z
pub unsafe fn CallMemberFunction2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x40b5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?getStartStop@UWMap4@FH4@@QEAAXHHAEAViterator@12@0@Z
pub unsafe fn FH4_UWMap4_getStartStop(this: *mut FH4_UWMap4, p0: i32, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x40b74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FH4_UWMap4, i32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?getStateFromIterators@UWMap4@FH4@@SAHAEBViterator@12@H0H0@Z
pub unsafe fn FH4_UWMap4_getStateFromIterators(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@AEAPEBDD@Z
pub unsafe fn DName_DName(p0: *mut ::core::ffi::c_void, p1: i8) -> () {
    let address = crate::resolve(0x41fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEAV0@@Z
pub unsafe fn DName_DName_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42098);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DName@@QEAA@PEBD@Z
pub unsafe fn DName_DName_3(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x42124);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0pcharNode@@QEAA@PEBDH@Z
pub unsafe fn pcharNode_pcharNode(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x422a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??4DName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@AEBV0@@Z
pub unsafe fn DName_operator_2(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@D@Z
pub unsafe fn DName_operator_3(this: *mut DName, p0: i8) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x424dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, i8) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YDName@@QEAAAEAV0@PEBD@Z
pub unsafe fn DName_operator_4(this: *mut DName, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z
pub unsafe fn Replicator_operator(this: *mut Replicator, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Replicator, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?append@DName@@AEAAXPEBVDNameNode@@@Z
pub unsafe fn DName_append(this: *mut DName, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x426d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?doPchar@DName@@AEAAXPEBDH@Z
pub unsafe fn DName_doPchar(this: *mut DName, p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x434d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DName, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@DNameStatusNode@@UEBADXZ
pub unsafe fn DNameStatusNode_getLastChar(this: *const DNameStatusNode) -> i8 {
    let address = crate::resolve(0x457d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@charNode@@UEBADXZ
pub unsafe fn charNode_getLastChar(this: *const charNode) -> i8 {
    let address = crate::resolve(0x457f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pDNameNode@@UEBADXZ
pub unsafe fn pDNameNode_getLastChar(this: *const pDNameNode) -> i8 {
    let address = crate::resolve(0x45800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pairNode@@UEBADXZ
pub unsafe fn pairNode_getLastChar(this: *const pairNode) -> i8 {
    let address = crate::resolve(0x45830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getLastChar@pcharNode@@UEBADXZ
pub unsafe fn pcharNode_getLastChar(this: *const pcharNode) -> i8 {
    let address = crate::resolve(0x45870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?getNumberOfDimensions@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getNumberOfDimensions() -> i32 {
    let address = crate::resolve(0x45a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DName@@QEBAPEADPEADH@Z
pub unsafe fn DName_getString(this: *const DName, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DName, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z
pub unsafe fn DNameStatusNode_getString(this: *const DNameStatusNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@charNode@@UEBAPEADPEAD0@Z
pub unsafe fn charNode_getString(this: *const charNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pDNameNode@@UEBAPEADPEAD0@Z
pub unsafe fn pDNameNode_getString(this: *const pDNameNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pairNode@@UEBAPEADPEAD0@Z
pub unsafe fn pairNode_getString(this: *const pairNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getString@pcharNode@@UEBAPEADPEAD0@Z
pub unsafe fn pcharNode_getString(this: *const pcharNode, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?getTypeEncoding@UnDecorator@@CAHXZ
pub unsafe fn UnDecorator_getTypeEncoding() -> i32 {
    let address = crate::resolve(0x47950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z
pub unsafe fn UnDecorator_getUndecoratedName(this: *mut UnDecorator, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut UnDecorator, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?length@DNameStatusNode@@UEBAHXZ
pub unsafe fn DNameStatusNode_length(this: *const DNameStatusNode) -> i32 {
    let address = crate::resolve(0x482b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DNameStatusNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@charNode@@UEBAHXZ
pub unsafe fn charNode_length(this: *const charNode) -> i32 {
    let address = crate::resolve(0x482c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const charNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pDNameNode@@UEBAHXZ
pub unsafe fn pDNameNode_length(this: *const pDNameNode) -> i32 {
    let address = crate::resolve(0x482d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pDNameNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pairNode@@UEBAHXZ
pub unsafe fn pairNode_length(this: *const pairNode) -> i32 {
    let address = crate::resolve(0x48300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pairNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?length@pcharNode@@UEBAHXZ
pub unsafe fn pcharNode_length(this: *const pcharNode) -> i32 {
    let address = crate::resolve(0x48360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const pcharNode) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCurrentState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetCurrentState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x498cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnwindTryBlock@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z
pub unsafe fn FrameHandler3_GetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x498fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetState@__FrameHandler3@@SAXPEA_KPEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_SetState(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x4992c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetUnwindTryBlock@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z
pub unsafe fn FrameHandler3_SetUnwindTryBlock(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x49940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?StateFromControlPc@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn FrameHandler3_StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49984);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StateFromControlPc@__FrameHandler4@@SAHPEAUFuncInfo4@FH4@@PEAU_xDISPATCHER_CONTEXT@@@Z
pub unsafe fn FrameHandler4_StateFromControlPc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float___float__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i16 {
    let address = crate::resolve(0x583d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____double_____short____double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x58468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____short____long_double_____short____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x584bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x58510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x58554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x585a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____float____float__long___float____float__long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: f32, p3: i32) -> i16 {
    let address = crate::resolve(0x585f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, f32, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x5865c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x586b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i16 {
    let address = crate::resolve(0x58700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____short___long_double____short__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i16) -> i16 {
    let address = crate::resolve(0x58744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i16) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z
pub unsafe fn crt_state_management_wrapped_invoke_short____cdecl____long_double____long___long_double____long__short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i16 {
    let address = crate::resolve(0x58798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct___crt_locale_pointers_____unsigned_short__struct___crt_locale_pointers____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x5884c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short__struct__iobuf_____unsigned_short__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x5884c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__iobuf_____wchar_t__struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x5884c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> u16 {
    let address = crate::resolve(0x588b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf_____struct__iobuf____unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x588f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u16 {
    let address = crate::resolve(0x58944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u16 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16) -> u16 {
    let address = crate::resolve(0x58988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16) -> u16 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32) -> i32 {
    let address = crate::resolve(0x589dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct___crt_locale_pointers_____unsigned_char__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u8, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58a2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u8, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_short__struct___crt_locale_pointers_____unsigned_short__unsigned_short__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58a8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u16, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x58aec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x58b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_locale_pointers_____int__int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x58c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_pointers_____int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCEPTION_POINTERS_____unsigned_long__struct__EXCEPTION_POINTERS____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct___crt_locale_pointers_____unsigned_int__struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x58ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32____int__struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64____int__struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____int__struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____int__struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___int__void____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x58ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_int___int__void_const____unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x58f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x58ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x58ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int___int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x58ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x59040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float___float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32) -> i32 {
    let address = crate::resolve(0x590e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32) -> i32 {
    let address = crate::resolve(0x59138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64) -> i32 {
    let address = crate::resolve(0x59194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____struct___crt_locale_pointers_____char_const____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5940c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5940c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x59678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___crt_locale_pointers_____char____wchar_t__struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x596c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____struct_tm____long_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int___int____unsigned_int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> i32 {
    let address = crate::resolve(0x59b18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__int__int___int____char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x59c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int__int__int___int____wchar_t_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x59cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_int__unsigned_int___unsigned_int____unsigned_int__unsigned_int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> i32 {
    let address = crate::resolve(0x59d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59d88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59d88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59d88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59dd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char_const_____char______uint64_t____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59e58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const_____struct__iobuf______char_const____char_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59ef8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_const____char_const____struct__iobuf_____struct__iobuf______char_const____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59f58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const_____struct__iobuf______wchar_t_const____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59fbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf_____struct__iobuf______wchar_t_const____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a01c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wchar_t_const_____wchar_t______uint64_t____wchar_t_const____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____struct__LDOUBLE____char____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char____struct___crt_locale_pointers_____struct__LDOUBLE____char____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int___struct__iobuf____long__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x5a3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int___struct__timespec32___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x5a488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int___struct__timespec64___int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x5a4d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x5acf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wchar_t_const____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x5acf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int___char_const____int__int__int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32) -> i32 {
    let address = crate::resolve(0x5ad50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int__int____int___char_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x5adb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ae2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ae2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf32____char_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ae7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utimbuf64____char_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_____char_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5af1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32____char_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5af6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat32i64____char_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5afbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64____char_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b00c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat64i32____char_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b05c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int__int__int____int___wchar_t_const____int__int__int__int____int__int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: i32, p4: i32, p5: *mut ::core::ffi::c_void, p6: i32) -> i32 {
    let address = crate::resolve(0x5b334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, i32, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b3ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b3ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf32____wchar_t_const____struct___utimbuf32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b3fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___utimbuf64____wchar_t_const____struct___utimbuf64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__iobuf_____wchar_t_const____struct__iobuf____int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b49c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32____wchar_t_const____struct__stat32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b4ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat32i64____wchar_t_const____struct__stat32i64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b53c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64____wchar_t_const____struct__stat64___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b58c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__stat64i32____wchar_t_const____struct__stat64i32___int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b5dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x5ba04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__struct__diskfree_t_____unsigned_int__struct__diskfree_t____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5ba50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____struct_tm____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5baa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsigned_int___struct_tm____unsigned_int__unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> u32 {
    let address = crate::resolve(0x5bae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const_____unsigned_char_const____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_int(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x5bbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bc80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____char______int__struct___crt_locale_pointers_____char_const____char______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const____wchar_t______int__struct___crt_locale_pointers_____wchar_t_const____wchar_t______int__struct___crt_locale_pointers____unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bd48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5bdac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x5bde8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: i32) -> f32 {
    let address = crate::resolve(0x5bde8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x5bde8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> f64 {
    let address = crate::resolve(0x5bde8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___float__unsigned_int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: u32) -> f32 {
    let address = crate::resolve(0x5be4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, u32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__float___float__float__float__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: f32) -> f32 {
    let address = crate::resolve(0x5bea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, f32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____float__float__int____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: f32, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5bf10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5bfd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int___float__float_const____int__float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f32, p2: *mut ::core::ffi::c_void, p3: i32) -> f32 {
    let address = crate::resolve(0x5c024);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f32, *mut ::core::ffi::c_void, i32) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5c088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5c0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t_______wchar_t_const____wchar_t______float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5c140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____float(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f32 {
    let address = crate::resolve(0x5c19c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: f64) -> f64 {
    let address = crate::resolve(0x5c278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> f64 {
    let address = crate::resolve(0x5c2d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___double__unsigned_int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: u32) -> f64 {
    let address = crate::resolve(0x5c330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, u32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__double___double__double__double__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: f64) -> f64 {
    let address = crate::resolve(0x5c384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, f64) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double__int_____double__double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: f64, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c3f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c4b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_____double__double____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c508);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____double__double_const____int___double__double_const____int__double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: *mut ::core::ffi::c_void, p3: i32) -> f64 {
    let address = crate::resolve(0x5c55c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, *mut ::core::ffi::c_void, i32) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____char______struct___crt_locale_pointers_____char_const____char______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___crt_locale_pointers_____char_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c62c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t______struct___crt_locale_pointers_____wchar_t_const____wchar_t______struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct___crt_locale_pointers_____wchar_t_const____struct___crt_locale_pointers____double(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> f64 {
    let address = crate::resolve(0x5c6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> f64 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ca64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_____unsigned_char____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ca64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_const____struct_tm(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ca64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int___int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cb38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___int__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cb78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____int___unsigned_long__char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cbec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int_____double__int__int____int____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: f64, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cc4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, f64, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ccc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iobuf_____char____int__struct__iobuf____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_locale_pointers_____char____struct___crt_locale_pointers____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____struct___crt_locale_pointers_____unsigned_char____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const_____char_const____char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const_____wchar_t_const____wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___crt_locale_pointers_____wchar_t____struct___crt_locale_pointers____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const_____unsigned_char_const____unsigned_char_const____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cd74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____char____char_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cdd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____struct_tm_const____char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int___unsigned_char____unsigned_int__unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5cff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_int__struct___crt_locale_pointers_____unsigned_char____unsigned_int__struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int__struct___crt_locale_pointers_____unsigned_char_const____unsigned_int__struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d18c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char_______unsigned_char____unsigned_char_const____unsigned_char______unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____unsigned_char______struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d2ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____unsigned_char_const____struct___crt_locale_pointers____unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const_____unsigned_char_const____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char_const____struct___crt_locale_pointers____unsigned_char(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl____int__wchar_t_const_____int__wchar_t_const____struct___crt_locale_pointers(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_____int__char_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_const_____int__wchar_t_const____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____int___char_const____char_const____int__struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____char_const____struct__iobuf_____char_const____char_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d6a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const____wchar_t_const____struct__iobuf_____wchar_t_const____wchar_t_const____struct__iobuf____struct__iobuf(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void_const____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d7dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z
pub unsafe fn crt_state_management_wrapped_invoke_void______cdecl____void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const______void_const____void____unsigned_int____unsigned_int__int____cdecl____void_const____void_const_____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d8c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5da18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const_____int__wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5da58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int___long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5daa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar_t____int___unsigned_long__wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wchar_t____int__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5db68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struct__iobuf_____wchar_t____int__struct__iobuf____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dbb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_const_____wchar_t____wchar_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dc18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t___wchar_t____wchar_t__wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dd24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5dddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____struct_tm_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5de20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int64_t_const____wchar_t(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5de64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z
pub unsafe fn crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned_char_const____unsigned_int___unsigned_char_const____unsigned_int__unsigned_char_const(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5df70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int___unsigned_int__unsigned_int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> () {
    let address = crate::resolve(0x5dfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x5e020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char____char____int__void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x5e060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_const____char_const____char_const_____char____char_const____char_const____char_const____char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const_____unsigned_char____unsigned_char_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e128);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned_char_const____struct___crt_locale_pointers_____unsigned_char____unsigned_char_const____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointers_____struct___crt_locale_pointers____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char_____struct__iobuf____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e29c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const_____wchar_t____wchar_t_const____wchar_t_const____wchar_t_const____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e2e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const____char_____char_const____char_const____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e354);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char____char____char_____char_const____char____char____char____char____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_const____wchar_t_____wchar_t_const____wchar_t_const____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e41c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t_____wchar_t_const____wchar_t____wchar_t____wchar_t____wchar_t____void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e4bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z
pub unsafe fn crt_state_management_wrapped_invoke_void____cdecl____void___void(this: *mut crt_state_management, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5e528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_sopen@@YAHQEBDHHH@Z
pub unsafe fn sopen(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x5f3ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z
pub unsafe fn crt_strtox_assemble_floating_point_infinity(this: *mut crt_strtox, p0: bool, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x66af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox, bool, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x6cbb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ
pub unsafe fn crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing_deallocate(this: *mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () {
    let address = crate::resolve(0x6cbb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get_flags@__crt_stdio_stream@@QEBAJXZ
pub unsafe fn crt_stdio_stream_get_flags(this: *const crt_stdio_stream) -> i32 {
    let address = crate::resolve(0x74298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_stream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1scoped_global_state_reset@__crt_state_management@@QEAA@XZ
pub unsafe fn crt_state_management_scoped_global_state_reset_scoped_global_state_reset_2(this: *mut crt_state_management_scoped_global_state_reset) -> () {
    let address = crate::resolve(0x746f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_state_management_scoped_global_state_reset) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?lowio_handle@__crt_stdio_stream@@QEBAHXZ
pub unsafe fn crt_stdio_stream_lowio_handle(this: *const crt_stdio_stream) -> i32 {
    let address = crate::resolve(0x753fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_stream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7a254);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x7a2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a34c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a3c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7a444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool {
    let address = crate::resolve(0x7a4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a53c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7a5b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b08c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b0c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b10c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b184);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b1c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__string_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7b248);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () {
    let address = crate::resolve(0x7b288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x7b288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () {
    let address = crate::resolve(0x7b288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA@XZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () {
    let address = crate::resolve(0x7b288);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ
pub unsafe fn crt_stdio_input_scanset_storage_2_data(this: *const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_storage_2) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 {
    let address = crate::resolve(0x7b5bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x7b5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_char_get(this: *mut crt_stdio_input_stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x7b634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_get(this: *mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x7b65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 {
    let address = crate::resolve(0x7b778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7b838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7b8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7b9f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7baf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x7bb84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x7bc14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_state(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7bc80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bd14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7bebc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7bf14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_char) -> bool {
    let address = crate::resolve(0x7bf68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_scan_scanset_range(this: *mut crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x7c120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ
pub unsafe fn crt_stdio_input_format_string_parser_char_set_wide_for_c_s_or_scanset(this: *mut crt_stdio_input_format_string_parser_char) -> () {
    let address = crate::resolve(0x7c348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_format_string_parser_char) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z
pub unsafe fn crt_stdio_input_scanset_buffer_wchar_t_test(this: *const crt_stdio_input_scanset_buffer_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x7c370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_scanset_buffer_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x7c3cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x7c408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_char_unget(this: *mut crt_stdio_input_stream_input_adapter_char, p0: i32) -> () {
    let address = crate::resolve(0x7c448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_char, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z
pub unsafe fn crt_stdio_input_stream_input_adapter_wchar_t_unget(this: *mut crt_stdio_input_stream_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x7c46c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_stream_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ
pub unsafe fn crt_stdio_input_format_string_parser_wchar_t_validate(this: *const crt_stdio_input_format_string_parser_wchar_t) -> bool {
    let address = crate::resolve(0x7c498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_input_format_string_parser_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x7c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool {
    let address = crate::resolve(0x7c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t_validate(this: *const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7c4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_strtox_input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cf2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cf2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cf2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_signed_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7cfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_char__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__char(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_short__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d41c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d41c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d41c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_unsigned_int__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_int64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_extract_argument_from_va_list_uint64_t__int64_t(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d87c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d87c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_extract_argument_from_va_list_wchar_t__wchar_t(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7d87c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_is_integral_specifier_char(p0: i8) -> bool {
    let address = crate::resolve(0x7d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i8) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x7d934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x7d934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_is_integral_specifier_wchar_t(p0: u16) -> bool {
    let address = crate::resolve(0x7d934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer_parse_into_buffer_unsigned_int(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: u32, p2: bool) -> () {
    let address = crate::resolve(0x7d9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, u32, bool) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z
pub unsafe fn crt_stdio_output_force_decimal_point(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7e13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_parse_int_from_format_string(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x7e4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7e77c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 {
    let address = crate::resolve(0x7ea48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7ed0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7ef50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x7f260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_should_format(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_should_format(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7f570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f6d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x7f9bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x7fb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7fca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7fe40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x7ffdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x80178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x80314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8055c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x807b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x809f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x80c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x80f58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x811fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x81268);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x81268);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_Z(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x81268);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x813d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x813d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_Z(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x813d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x814d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x814d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x814d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x814d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x81670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x81670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_a(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x81670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_a(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x81a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81c74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x81d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81e18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_c_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x81ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x821a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x821a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_integer(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x821a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x82334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x824c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x824c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_integer(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x824c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x8265c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x826f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x826f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_n(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x826f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x827f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x827f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_n(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x827f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x82900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x82900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x82900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x82988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x82988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_type_case_s(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x82988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_type_case_s(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x82cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x82cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x82cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_field_width(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x82e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x82e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_update_precision(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x82e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_update_precision(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x82f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_validate(this: *const crt_stdio_output_string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x83078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x83134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x83134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x83134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x83278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x83278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_beginning_of_format_character(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x83278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x833c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x833c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ
pub unsafe fn crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x833f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool {
    let address = crate::resolve(0x833f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x833f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ
pub unsafe fn crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_validate_and_update_state_at_end_of_format_string(this: *mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool {
    let address = crate::resolve(0x834a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x83548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x83548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__stream_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x83674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__string_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x83744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x83744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x83824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_string_output_adapter_wchar_t_write_string(this: *const crt_stdio_output_string_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x838d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_string_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z
pub unsafe fn crt_stdio_path_requires_backslash(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x84fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z
pub unsafe fn crt_stdio_path_requires_backslash_2(p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x85000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_char___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x96dbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z
pub unsafe fn crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_output_adapter_wchar_t___char(this: *mut crt_stdio_output, p0: *mut ::core::ffi::c_void, p1: i8, p2: i32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x96e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output, *mut ::core::ffi::c_void, i8, i32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x96e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x97090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_process(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 {
    let address = crate::resolve(0x97348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x97550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x97788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_process(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x97a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_normal_common(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_size(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x97ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_size(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x981d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_state_case_type(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool {
    let address = crate::resolve(0x98574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_state_case_type(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x98a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__format_validation_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__positional_parameter_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z
pub unsafe fn crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x98cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_char__class___crt_stdio_output__console_output_adapter_char___class___crt_stdio_output__standard_base_char__class___crt_stdio_output__console_output_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x98d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x98d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z
pub unsafe fn crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_stored_string_tchar(this: *mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: u16) -> bool {
    let address = crate::resolve(0x98d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_output_output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t___class___crt_stdio_output__standard_base_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, u16) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char_write_string_impl(this: *const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x98e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_char__class___crt_stdio_output__console_output_adapter_char, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?write_string_impl@?$output_adapter_common@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z
pub unsafe fn crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t_write_string_impl(this: *const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x98ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const crt_stdio_output_output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_wchar_t, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9b5d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9b650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9b6cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_floating_point_specifier_t_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9b748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_float(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9bdb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_float(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9bdf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_write_floating_point_double(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9be30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_write_floating_point_double(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x9be70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ
pub unsafe fn crt_stdio_input_console_input_adapter_wchar_t_get(this: *mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x9bf44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 {
    let address = crate::resolve(0x9bf6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char) -> i8 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_get(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 {
    let address = crate::resolve(0x9bfac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 {
    let address = crate::resolve(0x9c08c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 {
    let address = crate::resolve(0x9c13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9c1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_conversion_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9c2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_integer_specifier(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9c3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_integer_specifier(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, p0: u32, p1: bool) -> bool {
    let address = crate::resolve(0x9c470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t, u32, bool) -> bool = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_literal_character_tchar(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, p0: i8) -> bool {
    let address = crate::resolve(0x9c500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char, i8) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_state(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9c570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_state(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9c608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char_process_whitespace(this: *mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool {
    let address = crate::resolve(0x9c754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_char__class___crt_stdio_input__console_input_adapter_char) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ
pub unsafe fn crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_process_whitespace(this: *mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool {
    let address = crate::resolve(0x9c7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_stdio_input_input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t) -> bool = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, p0: i8) -> () {
    let address = crate::resolve(0x9c818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char, i8) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z
pub unsafe fn crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t_unget(this: *mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, p0: u16) -> () {
    let address = crate::resolve(0x9c85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_strtox_input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t, u16) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa068c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_public_dynamic_resizing(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa0808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ
pub unsafe fn crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing_detach(this: *mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xa0a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?__crt_time_is_day_valid@@YA_NHHH@Z
pub unsafe fn crt_time_is_day_valid(p0: i32, p1: i32, p2: i32) -> bool {
    let address = crate::resolve(0xa6e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, i32) -> bool = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__crt_time_is_leap_year@J@@YA_NJ@Z
pub unsafe fn crt_time_is_leap_year_long(p0: i32) -> bool {
    let address = crate::resolve(0xa7fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> bool = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z
pub unsafe fn crt_char_traits_char_set_variable_in_environment_nolock_char____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa9c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z
pub unsafe fn crt_char_traits_wchar_t_set_variable_in_environment_nolock_wchar_t____int(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xa9ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z
pub unsafe fn acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffer_internal_dynamic_resizing(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xb3a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

