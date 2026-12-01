// Windissect exact-build RVA call helpers. DO NOT EDIT.
// Configure set_resolver() with a loader that validates the expected build.
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdlib>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed direct calls currently require the Windows x64 ABI"
#endif

namespace windissect_calls {
using ResolveRva = const void* (*)(std::uint32_t);
#if defined(_WIN32)
extern "C" __declspec(dllimport) void* __stdcall GetModuleHandleW(const wchar_t*);
[[nodiscard]] inline const void* default_resolver(std::uint32_t rva) {
static constexpr wchar_t module_name[13] = {0x0075, 0x0063, 0x0072, 0x0074, 0x0062, 0x0061, 0x0073, 0x0065, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000};
const auto base = static_cast<const std::uint8_t*>(GetModuleHandleW(module_name));
if (base == nullptr) return nullptr;
const auto pe = *reinterpret_cast<const std::uint32_t*>(base + 0x3c);
const auto live_timestamp = *reinterpret_cast<const std::uint32_t*>(base + pe + 8);
const auto image_size = *reinterpret_cast<const std::uint32_t*>(base + pe + 80);
if (live_timestamp != 15174889U || rva >= image_size) return nullptr;
return base + rva;
}
inline ResolveRva resolver = nullptr; // Explicit identity/lifetime-validating resolver required.
#else
inline ResolveRva resolver = nullptr;
#endif
inline void set_resolver(ResolveRva value) noexcept { resolver = value; }
[[nodiscard]] inline const void* require(std::uint32_t rva) {
if (resolver == nullptr) std::abort();
const void* address = resolver(rva);
if (address == nullptr) std::abort();
return address;
}
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "c04daeba7e7c4b711d33993ab4c51a2e087f98f4211aea0dcb3a216656ba0ab7"; }

// RVA 0x15FC; ??$__acrt_convert_wcs_mbs_cp@D_WV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_char__wchar_t__class__lambda_7c9dea7b4ca7285d2_1b77172cd6760f0a(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15FCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x180C; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180CU)));
    target(self);
}

// RVA 0x180C; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180CU)));
    target(self);
}

// RVA 0x1FD4; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_c531d82a7bf45026(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2544; ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t__821adb9e11f5826f(void* self, const void* p0, const void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2544U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x25C0; ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_WAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__write_character_without_count_update(const void* self, std::uint16_t p0, void* p1) {
    using Fn = bool (*)(const void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25C0U)));
    return target(self, p0, p1);
}

// RVA 0x25FC; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_087c288729990ea6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25FCU)));
    return target(self);
}

// RVA 0x29D4; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3091490f2ac3f1a8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29D4U)));
    return target(self);
}

// RVA 0x2BEC; ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_cha_e9787b28d1e43f40(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BECU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x3094; ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z; PDB internal.
[[nodiscard]] inline bool acrt_stdio_char_traits_char__validate_stream_is_ansi_if_required(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3094U)));
    return target(p0);
}

// RVA 0x39F0; ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F0U)));
    return target(self);
}

// RVA 0x3AB8; ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AB8U)));
    target(self);
}

// RVA 0x3B30; ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B30U)));
    return target(self);
}

// RVA 0x3B94; ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_5ec64b502d24a65e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B94U)));
    return target(self, p0, p1);
}

// RVA 0x3CF8; ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF8U)));
    return target(self);
}

// RVA 0x3D20; ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D20U)));
    target(self, p0);
}

// RVA 0x3F20; ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F20U)));
    return target(self);
}

// RVA 0x3F78; ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void string_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F78U)));
    target(self, p0);
}

// RVA 0x3F9C; ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void c_string_character_source_char__unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F9CU)));
    target(self, p0);
}

// RVA 0x49C4; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5d28150cd4b2f0c2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49C4U)));
    return target(self);
}

// RVA 0x4C34; ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NDAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__write_character_without_count_update(const void* self, std::int8_t p0, void* p1) {
    using Fn = bool (*)(const void*, std::int8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C34U)));
    return target(self, p0, p1);
}

// RVA 0x5418; ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__string_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5418U)));
    return target(self);
}

// RVA 0x54F8; ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54F8U)));
    return target(self);
}

// RVA 0x5864; ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5864U)));
    return target(self);
}

// RVA 0x589C; ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t string_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x589CU)));
    return target(self);
}

// RVA 0x58C0; ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_747314875fdd4f58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58C0U)));
    return target(self);
}

// RVA 0x8594; ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__c360ea376260b4c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8594U)));
    return target(self);
}

// RVA 0x8E30; ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a01fda862adde63a(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E30U)));
    return target(self, p0, p1);
}

// RVA 0x8F20; ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void string_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F20U)));
    target(self, p0);
}

// RVA 0x8F60; ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t string_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F60U)));
    return target(self);
}

// RVA 0xB300; ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB300U)));
    return target(self);
}

// RVA 0xB7C0; ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7C0U)));
    return target(self);
}

// RVA 0xB8CC; ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8CCU)));
    target(self);
}

// RVA 0xB9C0; ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__0d3ab4738a1ae7da(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9C0U)));
    return target(self);
}

// RVA 0xE870; ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void c_string_character_source_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE870U)));
    target(self, p0);
}

// RVA 0x121A0; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_8350d248ec64fd6c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x121A0U)));
    return target(self);
}

// RVA 0x12430; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_44dd916572927cf2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12430U)));
    return target(self);
}

// RVA 0x12D20; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_887f0d3b6abd03eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12D20U)));
    return target(self);
}

// RVA 0x12EE0; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_0b6e0835cc5b8133(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12EE0U)));
    return target(self, p0);
}

// RVA 0x13180; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_82c77bb3554aa33c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13180U)));
    return target(self);
}

// RVA 0x134E0; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0b71532e965fb6ac(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x134E0U)));
    return target(self);
}

// RVA 0x13830; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_40606c449e253132(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13830U)));
    return target(self);
}

// RVA 0x13C40; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2f0bc66a9a8e1f22(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13C40U)));
    return target(self);
}

// RVA 0x14270; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_b6e31e2f400bc97c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14270U)));
    return target(self);
}

// RVA 0x144F0; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bb6925da5b25b762(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x144F0U)));
    return target(self);
}

// RVA 0x1499C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f10e53d893376(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1499CU)));
    return target(self);
}

// RVA 0x1499C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c341f36aa28c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1499CU)));
    return target(self);
}

// RVA 0x14A48; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4edc14303581b6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A48U)));
    return target(self);
}

// RVA 0x14E6C; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_88b56241306fff7b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14E6CU)));
    return target(self);
}

// RVA 0x14F70; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f2adce0616ab75c3(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14F70U)));
    return target(self, p0);
}

// RVA 0x15068; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_08ed6edd67e9b135(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15068U)));
    return target(self, p0);
}

// RVA 0x15254; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f2add40616ab7ff5(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15254U)));
    return target(self, p0);
}

// RVA 0x15400; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2579b74d19ace173(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15400U)));
    return target(self, p0);
}

// RVA 0x155FC; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_ae164ccb752adaa2(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x155FCU)));
    target(self, p0, p1);
}

// RVA 0x15988; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8401e81a964fb82b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15988U)));
    return target(self);
}

// RVA 0x15A88; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_08ed68dd67e9a703(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15A88U)));
    return target(self, p0);
}

// RVA 0x15B90; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_5394e7d2e74e2cb3(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15B90U)));
    return target(self, p0, p1);
}

// RVA 0x15C08; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2041ce06a1e8f3a7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15C08U)));
    return target(self, p0);
}

// RVA 0x15C08; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_084d71fdbdbca8b7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15C08U)));
    return target(self, p0);
}

// RVA 0x15D60; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1d7adfc2e0bdc8e2(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15D60U)));
    target(self, p0, p1);
}

// RVA 0x15FB0; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1513c1b0f1094abb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15FB0U)));
    return target(self);
}

// RVA 0x1610C; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561efee53d8914e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1610CU)));
    return target(self);
}

// RVA 0x16290; ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* formatting_buffer_scratch_data_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16290U)));
    return target(self);
}

// RVA 0x162B8; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4eca1430356320(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x162B8U)));
    return target(self);
}

// RVA 0x168BC; ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_crop_zeroes(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x168BCU)));
    target(self, p0, p1);
}

// RVA 0x16ABC; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_140759a224fbfd83(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16ABCU)));
    return target(self, p0, p1);
}

// RVA 0x16B34; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c421f36aa4090(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B34U)));
    return target(self);
}

// RVA 0x17100; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2579bd4d19aceba5(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17100U)));
    return target(self, p0);
}

// RVA 0x173F4; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_ace89df3c0261a67(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x173F4U)));
    return target(self, p0);
}

// RVA 0x173F4; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_6378f0bd0aea55f7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x173F4U)));
    return target(self, p0);
}

// RVA 0x17480; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69080d93520e0550(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17480U)));
    return target(self);
}

// RVA 0x17C40; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_0b6e0e35cc5b8b65(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17C40U)));
    return target(self, p0);
}

// RVA 0x189F0; ?update_locale_slow@__crt_cached_ptd_host@@AEAAXXZ; PDB internal.
inline void crt_cached_ptd_host_update_locale_slow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x189F0U)));
    target(self);
}

// RVA 0x18A90; ?force_synchronize_per_thread_data@__crt_cached_ptd_host@@AEAAPEAU__acrt_ptd@@XZ; PDB internal.
[[nodiscard]] inline void* crt_cached_ptd_host_force_synchronize_per_thread_data(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18A90U)));
    return target(self);
}

// RVA 0x18B8C; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_57c890001fe6a4bc(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B8CU)));
    target(self, p0, p1);
}

// RVA 0x18C34; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_59b9f7e9a1307b21(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18C34U)));
    return target(self, p0);
}

// RVA 0x1A514; ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_a48401d49c718098(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A514U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1A8E4; ??$__crt_time_is_leap_year@H@@YA_NH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_int(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A8E4U)));
    return target(p0);
}

// RVA 0x1A940; ??$__crt_time_elapsed_leap_years@H@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_time_elapsed_leap_years_int(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A940U)));
    return target(p0);
}

// RVA 0x1AC44; ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type__502339b2edd797e0(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AC44U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1AD54; ??$__crt_interlocked_read@J@@YAJPEDJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_interlocked_read_long(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AD54U)));
    return target(p0);
}

// RVA 0x1AF24; ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AF24U)));
    target(self, p0, p1);
}

// RVA 0x1AFD8; ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____vo_3e43891549198764(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AFD8U)));
    return target(self, p0, p1);
}

// RVA 0x1B048; ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B048U)));
    return target(self, p0, p1);
}

// RVA 0x1B13C; ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(void* self, void* p0, float p1, float p2) {
    using Fn = float (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B13CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B2E0; ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B2E0U)));
    return target(self, p0, p1);
}

// RVA 0x1B344; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char_______291e9e982880ff56(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B344U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1B4B0; ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B4B0U)));
    return target(self, p0, p1);
}

// RVA 0x1BC14; ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC14U)));
    return target(self, p0);
}

// RVA 0x1BFD0; ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node____39eca0e1551bece4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BFD0U)));
    target(self, p0, p1);
}

// RVA 0x1C014; ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar__fef02d6cd27d02e2(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C014U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1C148; ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void___void(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C148U)));
    return target(self, p0);
}

// RVA 0x1C2B8; ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double___double__int(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C2B8U)));
    return target(self, p0, p1);
}

// RVA 0x1C320; ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C320U)));
    return target(self, p0, p1);
}

// RVA 0x1C360; ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double___double__short(void* self, void* p0, double p1) {
    using Fn = std::int16_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C360U)));
    return target(self, p0, p1);
}

// RVA 0x1C3B4; ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C3B4U)));
    return target(self, p0);
}

// RVA 0x1C404; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___e1f8225f46045d88(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C404U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1C494; ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___u_e4af1f1e61792688(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C494U)));
    return target(self, p0);
}

// RVA 0x1C570; ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int____627b52342a868cbe(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C570U)));
    return target(self, p0, p1);
}

// RVA 0x1C74C; ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_578b1e2eb88b0b3e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C74CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1C98C; ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C98CU)));
    return target(self, p0);
}

// RVA 0x1C9D8; ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(void* self, void* p0, double p1, double p2) {
    using Fn = double (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C9D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CA50; ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__bc5c249dbebd1ef6(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CA50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CA8C; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t______5a0758a4fe544ff0(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CA8CU)));
    return target(self, p0, p1);
}

// RVA 0x1CB98; ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CB98U)));
    return target(self, p0, p1);
}

// RVA 0x1CBF4; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____559173ff92949640(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CBF4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1CD78; ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CD78U)));
    return target(self, p0, p1);
}

// RVA 0x1CE84; ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_d87b25ceddedff10(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE84U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1CEF4; ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______122d5234119ddeae(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CEF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CF74; ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void___int(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CF74U)));
    return target(self, p0);
}

// RVA 0x1D328; ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D328U)));
    return target(self, p0);
}

// RVA 0x1D384; ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long_b1f518005460d706(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D384U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1D464; ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double___double__double(void* self, void* p0, double p1) {
    using Fn = double (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D464U)));
    return target(self, p0, p1);
}

// RVA 0x1D4C4; ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D4C4U)));
    return target(self, p0);
}

// RVA 0x1DA68; ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DA68U)));
    return target(self, p0, p1);
}

// RVA 0x1DB64; ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_int______cdecl____void___int(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DB64U)));
    return target(self, p0);
}

// RVA 0x1DBFC; ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_97d40f26a51e0382(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DBFCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1DDF0; ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DDF0U)));
    return target(self, p0, p1);
}

// RVA 0x1DE50; ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DE50U)));
    return target(self, p0, p1);
}

// RVA 0x1DEE0; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____i_0ce1decb4ca41c3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DEE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E070; ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const____ch_a31af320866d5ac0(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E070U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1E0C0; ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E0C0U)));
    target(self, p0, p1);
}

// RVA 0x1E2E0; ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_87efda999b6f9dc0(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E2E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E360; ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____0b945becd401f9fc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E3C0; ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___936dc5abd550f416(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E3C0U)));
    return target(self, p0, p1);
}

// RVA 0x1E410; ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float___float__float(void* self, void* p0, float p1) {
    using Fn = float (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E410U)));
    return target(self, p0, p1);
}

// RVA 0x1E460; ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int___int__int(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E460U)));
    return target(self, p0, p1);
}

// RVA 0x1E4B0; ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E4B0U)));
    return target(self, p0, p1);
}

// RVA 0x1E5D0; ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E5D0U)));
    target(self, p0, p1);
}

// RVA 0x1E620; ?leave_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_leave_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E620U)));
    target(self);
}

// RVA 0x1E640; ?enter_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_enter_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E640U)));
    target(self);
}

// RVA 0x1E6D4; ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const__9d28ee73fcf743d6(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E6D4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E808; ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____double___double__long(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E808U)));
    return target(self, p0, p1);
}

// RVA 0x1E9A8; ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E9A8U)));
    return target(self, p0, p1);
}

// RVA 0x1E9F0; ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_929d4ef0a928c154(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E9F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1EA6C; ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_f5d0575b7f37213c(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EA6CU)));
    target(self, p0, p1);
}

// RVA 0x1EAB0; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___77202ec33d193a82(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EAB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1EC0C; ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____float___float__long(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EC0CU)));
    return target(self, p0, p1);
}

// RVA 0x1EC78; ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_fb07db07a1496e0a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EC78U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1ED08; ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struc_7ead0999510a5776(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1EFD8; ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___5a7d7027314e0dd2(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EFD8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1F06C; ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__8cb7bf29fb33e66c(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F06CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1F0E8; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t____be2601c0c03b30e0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F0E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1F310; ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____int___int__void(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F310U)));
    target(self, p0, p1);
}

// RVA 0x1F3EC; ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wch_24911fee2fda37ce(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F3ECU)));
    return target(self, p0, p1);
}

// RVA 0x1F514; ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F514U)));
    return target(self, p0, p1);
}

// RVA 0x1F55C; ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F55CU)));
    return target(self, p0);
}

// RVA 0x1F758; ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__e40228768163c476(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F758U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1F944; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_co_a0d49d24d3c0c7dc(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F944U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1FAA8; ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__80ee574d0d14b89a(void* self, const void* p0, const void* p1, std::uint32_t p2) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FAA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1FB84; ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_9008b3e27a0b0c9e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FB84U)));
    target(self, p0, p1, p2);
}

// RVA 0x1FBD4; ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____do_878fa319528089d2(void* self, void* p0, double p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FBD4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1FC44; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___0d51df96de3a9298(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FC44U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1FC9C; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____a7a4ec5ef384d94a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FC9CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1FD60; ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_long______cdecl____void___long(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD60U)));
    return target(self, p0);
}

// RVA 0x203CC; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_f788ae46380686e8b737efdd8c720d07>@@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@AEBV<lambda_f788ae46380686e8b737efdd8c720d07>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_f788ae46380686e8b_9746eca8937c869c(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203CCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x20480; ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global___acrt_get_utf8_acp_compatibility_codepage() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20480U)));
    return target();
}

// RVA 0x23A64; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_792e84b3d28f4a35(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23A64U)));
    return target(self, p0);
}

// RVA 0x255B8; ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_plus(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x255B8U)));
    return target(p0, p1);
}

// RVA 0x25C18; ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25C18U)));
    target(self);
}

// RVA 0x27198; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27198U)));
    target(self);
}

// RVA 0x27198; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27198U)));
    target(self);
}

// RVA 0x271C0; ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x271C0U)));
    return target(self);
}

// RVA 0x2780C; ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2780CU)));
    return target(self);
}

// RVA 0x27850; ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27850U)));
    target(self, p0);
}

// RVA 0x27890; ??R<lambda_74a2d8e426d717992967bf549d0b1d46>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_74a2d8e426d717992967bf549d0b1d46__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27890U)));
    return target(self);
}

// RVA 0x27890; ??R<lambda_b2e4b863da30a29f1a9fc7ecc6d00735>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_b2e4b863da30a29f1a9fc7ecc6d00735__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27890U)));
    return target(self);
}

// RVA 0x27890; ??R<lambda_c728f12739a3597330a783bb0930d4cc>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_c728f12739a3597330a783bb0930d4cc__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27890U)));
    return target(self);
}

// RVA 0x282C8; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_6907e893520dc671(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x282C8U)));
    return target(self);
}

// RVA 0x2835C; ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_d152baa10b9e6a8c(void* self, void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2835CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x283D8; ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x283D8U)));
    return target(self);
}

// RVA 0x2851C; ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool scanset_buffer_wchar_t__test(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2851CU)));
    return target(self, p0);
}

// RVA 0x28554; ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* scanset_storage_2__data(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28554U)));
    return target(self);
}

// RVA 0x28E3C; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_59b9f9e9a1307e87(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28E3CU)));
    return target(self, p0);
}

// RVA 0x28F0C; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_57c88e001fe6a156(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28F0CU)));
    target(self, p0, p1);
}

// RVA 0x29230; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed58dfee9e9b2c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29230U)));
    return target(self);
}

// RVA 0x292D8; ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____i_523f63cadfc880fc(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x292D8U)));
    return target(self, p0, p1);
}

// RVA 0x41404; ??$_CallSETranslator@V__FrameHandler3@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@K1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__CallSETranslator_class___FrameHandler3(void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5, void* p6, std::int32_t p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41404U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x41468; ??$_CallSETranslator@V__FrameHandler4@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@K1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__CallSETranslator_class___FrameHandler4(void* p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, void* p6, std::int32_t p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41468U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x414CC; ?CatchTryBlock@__FrameHandler3@@SAPEBU_s_TryBlockMapEntry@@PEBU_s_FuncInfo@@H@Z; PDB internal.
[[nodiscard]] inline const void* FrameHandler3_CatchTryBlock(const void* p0, std::int32_t p1) {
    using Fn = const void* (*)(const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x414CCU)));
    return target(p0, p1);
}

// RVA 0x41650; ?ExecutionInCatch@__FrameHandler3@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline bool FrameHandler3_ExecutionInCatch(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41650U)));
    return target(p0, p1);
}

// RVA 0x41680; ?ExecutionInCatch@__FrameHandler4@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z; PDB internal.
[[nodiscard]] inline bool FrameHandler4_ExecutionInCatch(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41680U)));
    return target(p0, p1);
}

// RVA 0x4168C; ?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToEmptyState(void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4168CU)));
    target(p0, p1, p2);
}

// RVA 0x416F8; ?FrameUnwindToEmptyState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z; PDB internal.
inline void FrameHandler4_FrameUnwindToEmptyState(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x416F8U)));
    target(p0, p1, p2);
}

// RVA 0x41730; ?GetEstablisherFrame@__FrameHandler3@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_GetEstablisherFrame(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41730U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x41804; ?GetEstablisherFrame@__FrameHandler4@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@0@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler4_GetEstablisherFrame(void* p0, void* p1, void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41804U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x41AE0; ?UnwindNestedFrames@__FrameHandler3@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEBU_s_FuncInfo@@HHPEBU_s_HandlerType@@PEAU_xDISPATCHER_CONTEXT@@E@Z; PDB internal.
inline void FrameHandler3_UnwindNestedFrames(void* p0, void* p1, void* p2, void* p3, void* p4, const void* p5, std::int32_t p6, std::int32_t p7, const void* p8, void* p9, std::uint8_t p10) {
    using Fn = void (*)(void*, void*, void*, void*, void*, const void*, std::int32_t, std::int32_t, const void*, void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41AE0U)));
    target(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x41BEC; ?UnwindNestedFrames@__FrameHandler4@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEAUFuncInfo4@FH4@@HHPEAUHandlerType4@5@PEAU_xDISPATCHER_CONTEXT@@E@Z; PDB internal.
inline void FrameHandler4_UnwindNestedFrames(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, std::int32_t p6, std::int32_t p7, void* p8, void* p9, std::uint8_t p10) {
    using Fn = void (*)(void*, void*, void*, void*, void*, void*, std::int32_t, std::int32_t, void*, void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41BECU)));
    target(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x422C0; ?_CallMemberFunction0@@YAXQEAX0@Z; PDB internal.
inline void global__CallMemberFunction0(const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x422C0U)));
    target(p0, p1);
}

// RVA 0x43BE4; ??$TypeMatchHelper@V__FrameHandler3@@@@YAHPEBU_s_HandlerType@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TypeMatchHelper_class___FrameHandler3(const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BE4U)));
    return target(p0, p1, p2);
}

// RVA 0x43D28; ??$TypeMatchHelper@V__FrameHandler4@@@@YAHPEAUHandlerType4@FH4@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TypeMatchHelper_class___FrameHandler4(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43D28U)));
    return target(p0, p1, p2);
}

// RVA 0x445D0; ?CxxCallCatchBlock@__FrameHandler3@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_CxxCallCatchBlock(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x445D0U)));
    return target(p0);
}

// RVA 0x447D0; ?CxxCallCatchBlock@__FrameHandler4@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler4_CxxCallCatchBlock(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x447D0U)));
    return target(p0);
}

// RVA 0x44A28; ?DecompHandler@HandlerMap4@FH4@@AEAAXXZ; PDB internal.
inline void HandlerMap4_DecompHandler(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A28U)));
    target(self);
}

// RVA 0x44C80; ?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToState(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C80U)));
    target(p0, p1, p2, p3);
}

// RVA 0x44E10; ?FrameUnwindToState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@H@Z; PDB internal.
inline void FrameHandler4_FrameUnwindToState(void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44E10U)));
    target(p0, p1, p2, p3);
}

// RVA 0x450FC; ?GetHandlerSearchState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetHandlerSearchState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x450FCU)));
    return target(p0, p1, p2);
}

// RVA 0x4531C; ?ReadEntry@UWMap4@FH4@@AEAAXPEAPEAE@Z; PDB internal.
inline void UWMap4_ReadEntry(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4531CU)));
    target(self, p0);
}

// RVA 0x453C0; ?_CallMemberFunction1@@YAXQEAX00@Z; PDB internal.
inline void global__CallMemberFunction1(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453C0U)));
    target(p0, p1, p2);
}

// RVA 0x453D0; ?_CallMemberFunction2@@YAXQEAX00H@Z; PDB internal.
inline void global__CallMemberFunction2(const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453D0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x453E8; ?getStartStop@UWMap4@FH4@@QEAAXHHAEAViterator@12@0@Z; PDB internal.
inline void UWMap4_getStartStop(void* self, std::int32_t p0, std::int32_t p1, void* p2, void* p3) {
    using Fn = void (*)(void*, std::int32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453E8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x454BC; ?getStateFromIterators@UWMap4@FH4@@SAHAEBViterator@12@H0H0@Z; PDB internal.
[[nodiscard]] inline std::int32_t UWMap4_getStateFromIterators(const void* p0, std::int32_t p1, const void* p2, std::int32_t p3, const void* p4) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x454BCU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x46978; ??$append@VDNameNode@@@DName@@AEAAXPEBVDNameNode@@@Z; PDB internal.
inline void DName_append_class_DNameNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46978U)));
    target(self, p0);
}

// RVA 0x469E0; ??$append@VDNameStatusNode@@@DName@@AEAAXPEBVDNameStatusNode@@@Z; PDB internal.
inline void DName_append_class_DNameStatusNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x469E0U)));
    target(self, p0);
}

// RVA 0x46A48; ??$append@VcharNode@@@DName@@AEAAXPEBVcharNode@@@Z; PDB internal.
inline void DName_append_class_charNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46A48U)));
    target(self, p0);
}

// RVA 0x46AB0; ??$append@VpcharNode@@@DName@@AEAAXPEBVpcharNode@@@Z; PDB internal.
inline void DName_append_class_pcharNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46AB0U)));
    target(self, p0);
}

// RVA 0x46B18; ??$doPchar@$00@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_1(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46B18U)));
    target(self, p0, p1);
}

// RVA 0x46BC0; ??$doPchar@$01@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_2(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46BC0U)));
    target(self, p0, p1);
}

// RVA 0x46BC0; ??$doPchar@$0A@@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_0(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46BC0U)));
    target(self, p0, p1);
}

// RVA 0x47070; ??YDName@@QEAAAEAV0@AEBUStringLiteral@@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47070U)));
    return target(self, p0);
}

// RVA 0x470F4; ??YDName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x470F4U)));
    return target(self, p0);
}

// RVA 0x4717C; ??YDName@@QEAAAEAV0@D@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_3(void* self, std::int8_t p0) {
    using Fn = void* (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4717CU)));
    return target(self, p0);
}

// RVA 0x47264; ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z; PDB internal.
[[nodiscard]] inline void* Replicator_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47264U)));
    return target(self, p0);
}

// RVA 0x48174; ?doPchar@DName@@AEAAXD@Z; PDB internal.
inline void DName_doPchar(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48174U)));
    target(self, p0);
}

// RVA 0x4A8F0; ?getLastChar@DNameStatusNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DNameStatusNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A8F0U)));
    return target(self);
}

// RVA 0x4A910; ?getLastChar@charNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t charNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A910U)));
    return target(self);
}

// RVA 0x4A920; ?getLastChar@pDNameNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pDNameNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A920U)));
    return target(self);
}

// RVA 0x4A960; ?getLastChar@pairNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pairNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A960U)));
    return target(self);
}

// RVA 0x4A9C0; ?getLastChar@pcharNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pcharNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9C0U)));
    return target(self);
}

// RVA 0x4AB44; ?getNumberOfDimensions@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getNumberOfDimensions() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB44U)));
    return target();
}

// RVA 0x4C03C; ?getString@DName@@QEBAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* DName_getString(const void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C03CU)));
    return target(self, p0, p1);
}

// RVA 0x4C0F0; ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* DNameStatusNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C0F0U)));
    return target(self, p0, p1);
}

// RVA 0x4C140; ?getString@charNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* charNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C140U)));
    return target(self, p0, p1);
}

// RVA 0x4C160; ?getString@pDNameNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pDNameNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C160U)));
    return target(self, p0, p1);
}

// RVA 0x4C1A0; ?getString@pairNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pairNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C1A0U)));
    return target(self, p0, p1);
}

// RVA 0x4C210; ?getString@pcharNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pcharNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C210U)));
    return target(self, p0, p1);
}

// RVA 0x4CD2C; ?getTypeEncoding@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getTypeEncoding() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CD2CU)));
    return target();
}

// RVA 0x4D0A8; ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* UnDecorator_getUndecoratedName(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0A8U)));
    return target(self, p0, p1);
}

// RVA 0x4D9A0; ?length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D9A0U)));
    return target(self);
}

// RVA 0x4D9B0; ?length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D9B0U)));
    return target(self);
}

// RVA 0x4D9C0; ?length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D9C0U)));
    return target(self);
}

// RVA 0x4DA00; ?length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA00U)));
    return target(self);
}

// RVA 0x4DA70; ?length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA70U)));
    return target(self);
}

// RVA 0x4DBA0; ?raw_length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBA0U)));
    return target(self);
}

// RVA 0x4DBB0; ?raw_length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBB0U)));
    return target(self);
}

// RVA 0x4DBC0; ?raw_length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBC0U)));
    return target(self);
}

// RVA 0x4DBD0; ?raw_length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBD0U)));
    return target(self);
}

// RVA 0x4DBE0; ?raw_length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBE0U)));
    return target(self);
}

// RVA 0x4F02C; ?GetCurrentState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetCurrentState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F02CU)));
    return target(p0, p1, p2);
}

// RVA 0x4F05C; ?GetUnwindTryBlock@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetUnwindTryBlock(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F05CU)));
    return target(p0, p1, p2);
}

// RVA 0x4F08C; ?SetState@__FrameHandler3@@SAXPEA_KPEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetState(void* p0, const void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F08CU)));
    target(p0, p1, p2);
}

// RVA 0x4F0A0; ?SetUnwindTryBlock@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetUnwindTryBlock(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0A0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4F0E4; ?StateFromControlPc@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_StateFromControlPc(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0E4U)));
    return target(p0, p1);
}

// RVA 0x4F0F4; ?StateFromControlPc@__FrameHandler4@@SAHPEAUFuncInfo4@FH4@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler4_StateFromControlPc(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0F4U)));
    return target(p0, p1);
}

// RVA 0x4FF1C; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF1CU)));
    target(p0);
}

// RVA 0x50060; ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void string_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50060U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x50108; ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void string_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50108U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x5363C; ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5363CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x536A4; ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_86fe4f5aa543f39e(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536A4U)));
    return target(self, p0, p1);
}

// RVA 0x53C9A; ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_6666bcfb11c30bb0(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C9AU)));
    return target(self, p0);
}

// RVA 0x53DA8; ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DA8U)));
    return target(self);
}

// RVA 0x53DA8; ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_w_af30ec3d1c206b1c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DA8U)));
    return target(self);
}

// RVA 0x53DA8; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DA8U)));
    return target(self);
}

// RVA 0x53DA8; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DA8U)));
    return target(self);
}

// RVA 0x53DA8; ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DA8U)));
    return target(self);
}

// RVA 0x53DDA; ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEAV__crt_cached_ptd_host@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t__7de60b716cd1afbb(void* self, const void* p0, const void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DDAU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x53E54; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_397f4db32dd76612(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E54U)));
    return target(self, p0);
}

// RVA 0x53E54; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c02b879b152b2045(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E54U)));
    return target(self, p0);
}

// RVA 0x53E54; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7c445fdb82892eb2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E54U)));
    return target(self, p0);
}

// RVA 0x53F04; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6134bb548f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F04U)));
    return target(self);
}

// RVA 0x53F04; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613def598fb3db0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F04U)));
    return target(self);
}

// RVA 0x53F04; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972d2038ad0a48b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F04U)));
    return target(self);
}

// RVA 0x53FA8; ?validate@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_char__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53FA8U)));
    return target(self, p0);
}

// RVA 0x53FA8; ?validate@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_wchar_t__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53FA8U)));
    return target(self, p0);
}

// RVA 0x54054; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_68b8e4371a2109e6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54054U)));
    return target(self);
}

// RVA 0x54054; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_04c71a8b8e7f89d1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54054U)));
    return target(self);
}

// RVA 0x54054; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_35440de4eee23dc6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54054U)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_87ecb48e9df0acc0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_83dd33206d23cfe7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_b41abfe5431d03e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_62d89df525504e58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f21bccf853e3fc9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x5419C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_d73fa147ffabfab8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5419CU)));
    return target(self);
}

// RVA 0x54A12; ?__crt_time_is_day_valid@@YA_NHHH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_day_valid(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = bool (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A12U)));
    return target(p0, p1, p2);
}

// RVA 0x61D20; ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float___float__short(void* self, void* p0, float p1) {
    using Fn = std::int16_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D20U)));
    return target(self, p0, p1);
}

// RVA 0x61DB8; ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____double_____short_2aa431aaaf7bf134(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61DB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x61E0C; ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____long_double______8a9224d6bb7140be(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61E0CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x61E60; ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61E60U)));
    return target(self, p0, p1);
}

// RVA 0x61EA4; ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61EA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x61EF8; ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61EF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x61F48; ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____float__long___fl_7342c0e437af443e(void* self, void* p0, void* p1, float p2, std::int32_t p3) {
    using Fn = std::int16_t (*)(void*, void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61F48U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61FAC; ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61FACU)));
    return target(self, p0, p1);
}

// RVA 0x61FF0; ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62044; ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62044U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62094; ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62094U)));
    return target(self, p0, p1);
}

// RVA 0x620D8; ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____short___lo_8cc333dbbba3f0e2(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6212C; ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____long___lon_7117f3a4fdf4b188(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6212CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x621E0; ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___b77ee6d08f146fa4(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x621E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6224C; ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___a02ea5cc174259d0(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6224CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6224C; ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__cc604eca19ae3586(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6224CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x622B8; ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(void* self, void* p0, std::int32_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x622B8U)));
    return target(self, p0, p1);
}

// RVA 0x622F8; ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf____070d8663327c7a1c(void* self, void* p0, void* p1) {
    using Fn = std::uint16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x622F8U)));
    return target(self, p0, p1);
}

// RVA 0x62354; ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(void* self, void* p0) {
    using Fn = std::uint16_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62354U)));
    return target(self, p0);
}

// RVA 0x623A4; ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x623A4U)));
    return target(self, p0, p1);
}

// RVA 0x62400; ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(void* self, void* p0, std::uint8_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62450; ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct__ed9cbcfb569735ac(void* self, void* p0, std::uint8_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62450U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x624B0; ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_62cab274f08b0b72(void* self, void* p0, std::uint16_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x624B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x62510; ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62510U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6256C; ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_loca_6e152e8e4f1931be(void* self, void* p0, std::int32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6256CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x625C8; ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x625C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62614; ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62614U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62664; ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_po_c6b8d7fc0c2ec9fe(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62664U)));
    return target(self, p0, p1, p2);
}

// RVA 0x626CC; ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32_____574cf147da6b24ca(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6271C; ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64_____71cbcdf6eb84a940(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6271CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6276C; ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__663c143a51716664(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6276CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x627BC; ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____i_57daf34415dbc76e(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6280C; ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__54eb5fafdee517a6(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6280CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6285C; ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____i_ae428b68deb84c52(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6285CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x628AC; ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___21c6cf929159002a(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6290C; ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_2fc1137e06e4ed46(void* self, const void* p0, std::int32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::int32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6290CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x629BC; ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x629BCU)));
    return target(self, p0, p1);
}

// RVA 0x62A14; ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt__1d9c064c4595672c(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62A7C; ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A7CU)));
    return target(self, p0, p1);
}

// RVA 0x62B20; ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCE_bc3dc5397d1cb66e(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62B88; ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float___float__int(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B88U)));
    return target(self, p0, p1);
}

// RVA 0x62BE4; ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(void* self, void* p0, float p1, float p2) {
    using Fn = std::int32_t (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62BE4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62C40; ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(void* self, void* p0, double p1, double p2) {
    using Fn = std::int32_t (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x630A0; ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x630F0; ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___c_e452dcd9e43a80be(void* self, void* p0, void* p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63608; ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int____d448ce1c2f5e0a52(void* self, void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63608U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x636D8; ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__i_f3b1cd23537bb1a0(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636D8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x63744; ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int_7f440f0eb6a9deb2(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63744U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x637B0; ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_in_6d40731e74c59ab2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63810; ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63810U)));
    return target(self, p0, p1);
}

// RVA 0x6386C; ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6386CU)));
    return target(self, p0, p1);
}

// RVA 0x638AC; ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x638ACU)));
    return target(self, p0, p1);
}

// RVA 0x638EC; ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char__a55dd048acbbabbe(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x638ECU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6394C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6394CU)));
    return target(self, p0, p1);
}

// RVA 0x6398C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_07cd882a7b4a31a6(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6398CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x639EC; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_a2ef19b9caf06a60(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x639ECU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x63A50; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__813633e45de44e62(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63A50U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63AB0; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__8afdda2b32e7df4c(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x63B14; ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63B14U)));
    return target(self, p0, p1);
}

// RVA 0x63B54; ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wc_e7dc9fac4b79180a(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63B54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63D14; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____a232c078705428ba(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63D14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63D64; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____afe9a91df09da1c2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63D64U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63DC4; ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63DC4U)));
    return target(self, p0, p1);
}

// RVA 0x63E04; ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E04U)));
    return target(self, p0, p1);
}

// RVA 0x63E44; ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int__2f161ce63b5526be(void* self, void* p0, void* p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E44U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63F24; ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int____ac6f9188202d0ae8(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F24U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63F74; ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int____b583d1659374e44a(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F74U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63FC4; ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____bfc69f86d75694fe(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63FC4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64874; ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____c5a11250522a087a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64874U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64874; ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_f1da65fef877878a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64874U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64974; ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64974U)));
    return target(self, p0, p1, p2);
}

// RVA 0x649E0; ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_1aa7c58341b07186(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x64A44; ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_809c0a334e9a077e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A44U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x64ABC; ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt__9fef12cbe5714566(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64ABCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64B0C; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_1b69addf0cce42ce(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B0CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64B5C; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_80e548239af819fa(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64BAC; ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_7acfac2bb4b045b6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64BFC; ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_57861cbb260bfe5e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BFCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64C4C; ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_826d9a56b68a3658(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C4CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64C9C; ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_3495a0a54b33e296(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C9CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x64CEC; ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_398cbbdde29cff88(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64CECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x650C4; ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wcha_43f5acd4e3e11602(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65130; ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int___18ccb4c315d9bb3e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65130U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x651A8; ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___c_30c2c9d32be2ce6e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x651F8; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_7e5ef3b28a7af128(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x651F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65248; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_63656f8ef4d4873e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65248U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65298; ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__io_5d4a88c927b246b0(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65298U)));
    return target(self, p0, p1, p2);
}

// RVA 0x652E8; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e5c37371904aef42(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65338; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_d781343666e1426a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65338U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65388; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e9512720989b838c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65388U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6593C; ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___uns_2e735cf52e56c274(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6593CU)));
    return target(self, p0, p1);
}

// RVA 0x65994; ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsi_d9fd605249310252(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65994U)));
    return target(self, p0, p1, p2);
}

// RVA 0x659E0; ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_a1f3c185c51e507a(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65A48; ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_2f43d34326771342(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A48U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65A98; ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____stru_53adc8ded0675c0c(void* self, void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A98U)));
    return target(self, p0, p1);
}

// RVA 0x65AD8; ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsig_103e4c1ed554ce34(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65AD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65B28; ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_722f235d7b2fef74(void* self, const void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B28U)));
    return target(self, p0, p1);
}

// RVA 0x65B68; ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_cc13c53c7950a4c4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B68U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65BB8; ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int___int__long(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65BB8U)));
    return target(self, p0, p1);
}

// RVA 0x65C10; ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x65CC8; ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65CC8U)));
    return target(self, p0, p1);
}

// RVA 0x65D24; ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D24U)));
    return target(self, p0, p1);
}

// RVA 0x65D80; ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_29d293283263c158(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D80U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x65DE4; ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_ac7e4d4a72926908(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65DE4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65E34; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___7998b8a05db560b4(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65E34U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x65E98; ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct____321c4379d4a55028(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65E98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65EE8; ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_5f56c1875ba63650(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65EE8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x65F4C; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____ccda0e2ce549ef5c(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65F4CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x65FB0; ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65FB0U)));
    return target(self, p0);
}

// RVA 0x65FEC; ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65FECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x66058; ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___flo_4c5fa98b218c6e10(void* self, void* p0, float p1, std::uint32_t p2) {
    using Fn = float (*)(void*, void*, float, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66058U)));
    return target(self, p0, p1, p2);
}

// RVA 0x660AC; ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x660ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x66118; ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__float___flo_e4e10b1fc1ccf61c(void* self, void* p0, float p1, float p2, float p3) {
    using Fn = float (*)(void*, void*, float, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66118U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66188; ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____flo_b89bca17a0b567bc(void* self, void* p0, float p1, float p2, void* p3) {
    using Fn = float (*)(void*, void*, float, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66188U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66248; ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(void* self, void* p0, float p1, void* p2) {
    using Fn = float (*)(void*, void*, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66248U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6629C; ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int_41d7536632f3ed98(void* self, const void* p0, float p1, const void* p2, std::int32_t p3) {
    using Fn = float (*)(void*, const void*, float, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6629CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66300; ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(void* self, const void* p0, const void* p1) {
    using Fn = float (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66300U)));
    return target(self, p0, p1);
}

// RVA 0x6634C; ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char________e425da25d0d56082(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6634CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x663A8; ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char______s_edf19ba0e09a0090(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663A8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66414; ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__fe27042cc13b82f6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66414U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66470; ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__7479ef01eb5f9be8(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66470U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6654C; ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(void* self, void* p0, std::int32_t p1, double p2) {
    using Fn = double (*)(void*, void*, std::int32_t, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6654CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x665B8; ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x665B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66610; ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66610U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6667C; ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___d_046962af0be67fda(void* self, void* p0, double p1, std::uint32_t p2) {
    using Fn = double (*)(void*, void*, double, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6667CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x666D0; ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x666D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6673C; ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__double___fb73f6fb7f1ae65c(void* self, void* p0, double p1, double p2, double p3) {
    using Fn = double (*)(void*, void*, double, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6673CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x667AC; ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__int______9fcc8dca534a16d8(void* self, void* p0, double p1, double p2, void* p3) {
    using Fn = double (*)(void*, void*, double, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6686C; ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6686CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x668C0; ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_____doubl_a77e7fefb7868666(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x668C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66914; ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_const_____9b12a808b2dfdb04(void* self, const void* p0, double p1, const void* p2, std::int32_t p3) {
    using Fn = double (*)(void*, const void*, double, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66914U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66978; ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______7ad27090e80649dc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66978U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x669E4; ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___c_282930957f0ec9f4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x669E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66A40; ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_430101b5b91898cc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66AAC; ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct__1be2522feea4390c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x66FE4; ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int___int__char(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66FE4U)));
    return target(self, p0, p1);
}

// RVA 0x67024; ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67024U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x670A0; ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____i_9616579bfb853e0e(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67100; ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int__b7e28ca86023fdca(void* self, void* p0, double p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67100U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x67180; ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67180U)));
    return target(self, p0, p1);
}

// RVA 0x67180; ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e829c164f36c64ce(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67180U)));
    return target(self, p0, p1);
}

// RVA 0x671DC; ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x671DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6722C; ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iob_39df3e3d2f11be06(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6722CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6728C; ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_loc_797c94594c9bba16(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6728CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6728C; ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___2db9bd2f6fd02ce2(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6728CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x672F8; ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____c_cd0432efaad5930c(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x672F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67404; ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____stru_6d1e5f834d77a972(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67404U)));
    return target(self, p0, p1);
}

// RVA 0x67510; ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___6bc4161cc848f2fe(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67510U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67560; ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e7cfa8e3dcce809e(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67560U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x676C4; ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___3a378c81702e2398(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x676C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67718; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___9572a339850d220e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67718U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6777C; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___b285e139ab66c25e(void* self, const void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6777CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x677E4; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___49d3b2a08f2597ae(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x677E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6794C; ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_d26ea6724fd9ab54(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6794CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x679B8; ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_a4736149b19e94fe(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67A38; ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_170f283c8bd7ba2e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67B44; ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B44U)));
    return target(self, p0);
}

// RVA 0x67B94; ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B94U)));
    return target(self, p0);
}

// RVA 0x67BE4; ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char__________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67BE4U)));
    return target(self, p0);
}

// RVA 0x67C34; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____fc3f0fd81e8a660a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C34U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67C84; ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_68bc22eb8caf1942(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C84U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67CD4; ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_co_22b2a31d6f5f687e(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67D24; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_3a0e5a7daacd50ec(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D24U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67D90; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_02d31f3eebf84762(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D90U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67DF4; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_ff8b54efa0fe5eb2(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67DF4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67E58; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___01a7f18e42fe643e(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E58U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67EBC; ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_ffe75bcfcfd8d776(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67EBCU)));
    return target(self, p0, p1);
}

// RVA 0x6800C; ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const_8379e7c29a42139e(void* self, const void* p0, const void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6800CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x680F8; ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void____un_2e636218538cafea(void* self, const void* p0, const void* p1, void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680F8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x681E4; ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x681E4U)));
    return target(self, p0, p1);
}

// RVA 0x68224; ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const____45129d7224599a62(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68224U)));
    return target(self, p0, p1, p2);
}

// RVA 0x68274; ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int__b2e424dc407c3796(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68274U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x682D4; ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wcha_567a13fad7c5bb96(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x682D4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x68324; ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___c_b67cc1162fcb8e86(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68324U)));
    return target(self, p0, p1, p2);
}

// RVA 0x68390; ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_0e1f1e46b5c74ae8(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68390U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6849C; ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t____0e23c9be3eb1f5fc(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6849CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x684F0; ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x684F0U)));
    return target(self, p0, p1);
}

// RVA 0x68534; ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____s_ae30a8435f5e43ba(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68534U)));
    return target(self, p0, p1);
}

// RVA 0x68578; ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int_c0eb35c43ae1c6f6(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68578U)));
    return target(self, p0, p1);
}

// RVA 0x68684; ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__9590b9541d5e942a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68684U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x68704; ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__7aad2d87d64170a6(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68704U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x68784; ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int_c78ed9f397aaf03a(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68784U)));
    target(self, p0, p1, p2);
}

// RVA 0x687D0; ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x687D0U)));
    target(self, p0, p1);
}

// RVA 0x68810; ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char_dc3067b8dafa8a04(void* self, void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68810U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x6886C; ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_e0e6146bc9e09e8e(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6886CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x688D8; ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__bc332f247d4bbf36(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x688D8U)));
    target(self, p0, p1, p2);
}

// RVA 0x68924; ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__6b4050665c3a1fb4(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68924U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x68980; ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointe_1a1044c76e9013c4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68980U)));
    target(self, p0, p1);
}

// RVA 0x689C4; ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x689C4U)));
    target(self, p0, p1);
}

// RVA 0x68A08; ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A08U)));
    target(self, p0, p1);
}

// RVA 0x68A4C; ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char______241fb502cd25f418(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A4CU)));
    target(self, p0, p1, p2);
}

// RVA 0x68A98; ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const___ff988c892bb6a3f8(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A98U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x68B04; ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const___fb3aa1262bea9ba6(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B04U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x68B60; ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char_b03e625530b8b44e(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B60U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x68BCC; ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_c_d122afbf8c954344(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68BCCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x68C28; ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C28U)));
    target(self, p0, p1);
}

// RVA 0x68C6C; ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t___452f440341b8e8fc(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C6CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x68CD8; ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void___void(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68CD8U)));
    target(self, p0);
}

// RVA 0x6A5F0; ?_sopen@@YAHQEBDHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__sopen(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5F0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x71CB8; ??R<lambda_85175643e3245fab8ee1d5c9ffbed652>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_85175643e3245fab8ee1d5c9ffbed652__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CB8U)));
    return target(self);
}

// RVA 0x71CB8; ??R<lambda_a4d13f8896d4166bcf1a62c02ca9256c>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_a4d13f8896d4166bcf1a62c02ca9256c__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CB8U)));
    return target(self);
}

// RVA 0x71CB8; ??R<lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CB8U)));
    return target(self);
}

// RVA 0x71CF4; ?as_double@floating_point_value@__crt_strtox@@QEBAAEANXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_double(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CF4U)));
    return target(self);
}

// RVA 0x71D34; ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_float(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D34U)));
    return target(self);
}

// RVA 0x71D74; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D74U)));
    target(self, p0, p1);
}

// RVA 0x71DC4; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71DC4U)));
    target(self, p0, p1);
}

// RVA 0x7DE88; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_d8593a27d1aa8c02b_ecc3d84e9cd6828e(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE88U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7F814; ?get_flags@__crt_stdio_stream@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t crt_stdio_stream_get_flags(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F814U)));
    return target(self);
}

// RVA 0x802E4; ?lowio_handle@__crt_stdio_stream@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t crt_stdio_stream_lowio_handle(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x802E4U)));
    return target(self);
}

// RVA 0x85080; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_0d5357399ffbe2c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85080U)));
    return target(self);
}

// RVA 0x850FC; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_dee6286b1b5ba92b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x850FCU)));
    return target(self);
}

// RVA 0x85178; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ee0355b3fa0e7ece(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85178U)));
    return target(self);
}

// RVA 0x851F4; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__aebbca73d5f1919f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851F4U)));
    return target(self);
}

// RVA 0x85270; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_cc615a87eb14904f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85270U)));
    return target(self);
}

// RVA 0x852EC; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_0f1401946dd83bd2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x852ECU)));
    return target(self);
}

// RVA 0x85368; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__953b99c4f974e981(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85368U)));
    return target(self);
}

// RVA 0x853E4; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__5fb40a5414069656(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853E4U)));
    return target(self);
}

// RVA 0x85D2C; ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_44b505900051d55e(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85D2CU)));
    return target(self, p0);
}

// RVA 0x85D68; ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_69ed003c86d75c5d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85D68U)));
    return target(self, p0);
}

// RVA 0x85DAC; ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ad3495de94d05eb8(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85DACU)));
    return target(self, p0);
}

// RVA 0x85DE8; ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a4383e474ccec439(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85DE8U)));
    return target(self, p0);
}

// RVA 0x85E24; ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_7c3a307f75635ef1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85E24U)));
    return target(self, p0);
}

// RVA 0x85E64; ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__dcd00540c49c3457(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85E64U)));
    return target(self, p0);
}

// RVA 0x85EA4; ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__98e533384986ff9c(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85EA4U)));
    return target(self, p0);
}

// RVA 0x85F00; ??R<lambda_1232a416a9149be513dc40db5f8b835d>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_1232a416a9149be513dc40db5f8b835d__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F00U)));
    return target(self);
}

// RVA 0x85F00; ??R<lambda_156378f40168adef48d7ddfcff3a1264>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_156378f40168adef48d7ddfcff3a1264__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F00U)));
    return target(self);
}

// RVA 0x85F00; ??R<lambda_987679f592fad43c4bd3fe4c5bcc8c0e>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_987679f592fad43c4bd3fe4c5bcc8c0e__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F00U)));
    return target(self);
}

// RVA 0x85F48; ??R<lambda_1db4d925c2db10274e92824f631ccf5d>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_1db4d925c2db10274e92824f631ccf5d__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F48U)));
    return target(self);
}

// RVA 0x85F48; ??R<lambda_bdd123a27a08a14f93fbf44b617d0736>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_bdd123a27a08a14f93fbf44b617d0736__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F48U)));
    return target(self);
}

// RVA 0x85F48; ??R<lambda_ee7c83d9f0cd4f1299194e0a8d424b67>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_ee7c83d9f0cd4f1299194e0a8d424b67__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F48U)));
    return target(self);
}

// RVA 0x85F90; ??R<lambda_283d5cd4935f5253d095a945c5771a1b>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_283d5cd4935f5253d095a945c5771a1b__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F90U)));
    return target(self);
}

// RVA 0x85F90; ??R<lambda_a9f975f7e8316be0241b8392d74a98d8>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_a9f975f7e8316be0241b8392d74a98d8__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F90U)));
    return target(self);
}

// RVA 0x85F90; ??R<lambda_ab71cf08e5e7ad30a15505f224e9f7a9>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_ab71cf08e5e7ad30a15505f224e9f7a9__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F90U)));
    return target(self);
}

// RVA 0x85FDC; ??R<lambda_2869a9057330eafa474e853b0696fc23>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_2869a9057330eafa474e853b0696fc23__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85FDCU)));
    return target(self);
}

// RVA 0x85FDC; ??R<lambda_3fab6266ebbbb6a80db50646f7fd7b75>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_3fab6266ebbbb6a80db50646f7fd7b75__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85FDCU)));
    return target(self);
}

// RVA 0x85FDC; ??R<lambda_6c6d19daa7c7d45df7f17119b7c25976>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_6c6d19daa7c7d45df7f17119b7c25976__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85FDCU)));
    return target(self);
}

// RVA 0x861E8; ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x861E8U)));
    return target(self);
}

// RVA 0x86380; ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86380U)));
    return target(self);
}

// RVA 0x863B8; ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863B8U)));
    return target(self);
}

// RVA 0x863F8; ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t stream_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863F8U)));
    return target(self);
}

// RVA 0x86420; ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t stream_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86420U)));
    return target(self);
}

// RVA 0x864EC; ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x864ECU)));
    return target(self);
}

// RVA 0x865A8; ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x865A8U)));
    return target(self);
}

// RVA 0x86660; ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_4a69c6ebf55014f9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86660U)));
    return target(self);
}

// RVA 0x86760; ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__517300b5c778ca8b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86760U)));
    return target(self);
}

// RVA 0x86860; ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_c5e1ceca471a26d7(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86860U)));
    return target(self, p0, p1);
}

// RVA 0x86930; ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__5595728d54aa9c59(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86930U)));
    return target(self, p0, p1);
}

// RVA 0x86A00; ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_9aa20d520bc1abd6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86A00U)));
    return target(self, p0);
}

// RVA 0x86A6C; ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86A6CU)));
    return target(self);
}

// RVA 0x86B00; ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86B00U)));
    return target(self);
}

// RVA 0x86C4C; ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86C4CU)));
    return target(self);
}

// RVA 0x86CA4; ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__a0b93d0fd2e81e11(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86CA4U)));
    return target(self);
}

// RVA 0x86CF8; ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86CF8U)));
    return target(self);
}

// RVA 0x86F88; ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86F88U)));
    return target(self);
}

// RVA 0x8712C; ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8712CU)));
    target(self);
}

// RVA 0x87154; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87154U)));
    target(self, p0);
}

// RVA 0x87190; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87190U)));
    target(self, p0);
}

// RVA 0x871D0; ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void stream_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x871D0U)));
    target(self, p0);
}

// RVA 0x871F4; ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void stream_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x871F4U)));
    target(self, p0);
}

// RVA 0x87220; ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87220U)));
    return target(self);
}

// RVA 0x87DFC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_230a4eff9ed83e97(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87DFCU)));
    return target(self, p0);
}

// RVA 0x87DFC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ce8d009fb719e80a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87DFCU)));
    return target(self, p0);
}

// RVA 0x87DFC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_66b940953b39c26f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87DFCU)));
    return target(self, p0);
}

// RVA 0x87EAC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_be04aa4af4aacb7f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87EACU)));
    return target(self, p0);
}

// RVA 0x87EAC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_2d296d35855ab204(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87EACU)));
    return target(self, p0);
}

// RVA 0x87EAC; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_bdeae13bfae2411f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87EACU)));
    return target(self, p0);
}

// RVA 0x87F60; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a6d82d33d76f2ec8(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87F60U)));
    return target(self, p0);
}

// RVA 0x87F60; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_262babab585e2491(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87F60U)));
    return target(self, p0);
}

// RVA 0x87F60; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_d76d169883a6b090(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87F60U)));
    return target(self, p0);
}

// RVA 0x88010; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_9c0e9ec03dec0180(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88010U)));
    return target(self, p0);
}

// RVA 0x88010; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_9a124e5891f6e65f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88010U)));
    return target(self, p0);
}

// RVA 0x88010; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_1b75783930361320(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88010U)));
    return target(self, p0);
}

// RVA 0x880C0; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a092e6f88e125fee(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x880C0U)));
    return target(self, p0);
}

// RVA 0x880C0; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_a68331a2dc72071b(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x880C0U)));
    return target(self, p0);
}

// RVA 0x880C0; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_0498900f28fea0c6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x880C0U)));
    return target(self, p0);
}

// RVA 0x88170; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_8caefd66e840c1d6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88170U)));
    return target(self, p0);
}

// RVA 0x88170; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_555b0bac0ea3a399(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88170U)));
    return target(self, p0);
}

// RVA 0x88170; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_635429c65ebca2b6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88170U)));
    return target(self, p0);
}

// RVA 0x88224; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_156b219ad8a5fdf2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88224U)));
    return target(self, p0);
}

// RVA 0x88224; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e3cd0605180e1dbf(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88224U)));
    return target(self, p0);
}

// RVA 0x88224; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_f6874ad48b91c8ca(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88224U)));
    return target(self, p0);
}

// RVA 0x882D0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_099d5e0eadda5dd6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x882D0U)));
    return target(self, p0);
}

// RVA 0x882D0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f8daed50695b8c21(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x882D0U)));
    return target(self, p0);
}

// RVA 0x882D0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_c736f1d3ab1c601e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x882D0U)));
    return target(self, p0);
}

// RVA 0x88380; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_48200b89fb9b326e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88380U)));
    return target(self, p0);
}

// RVA 0x88380; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_f3047e0329c6330f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88380U)));
    return target(self, p0);
}

// RVA 0x88380; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_6706265de3cc1e0e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88380U)));
    return target(self, p0);
}

// RVA 0x88430; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_f382ea7a7092306f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88430U)));
    return target(self, p0);
}

// RVA 0x88430; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_d58e3204e18a014a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88430U)));
    return target(self, p0);
}

// RVA 0x88430; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_ecc407ff8eda8da7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88430U)));
    return target(self, p0);
}

// RVA 0x884E0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_3c7d5f8d2c40b3f7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x884E0U)));
    return target(self, p0);
}

// RVA 0x884E0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_6a011c5839b461a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x884E0U)));
    return target(self, p0);
}

// RVA 0x884E0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_af231a0e7e945157(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x884E0U)));
    return target(self, p0);
}

// RVA 0x88590; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_7e59f2ac493ceff7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88590U)));
    return target(self, p0);
}

// RVA 0x88590; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_dec5a5fca2b53b48(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88590U)));
    return target(self, p0);
}

// RVA 0x88590; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_490604fce1f3d59f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88590U)));
    return target(self, p0);
}

// RVA 0x8863C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_953fcb4f2f453eef(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8863CU)));
    return target(self, p0);
}

// RVA 0x8863C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_b6c3a175e1b8b5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8863CU)));
    return target(self, p0);
}

// RVA 0x8863C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_4e19bc6c8f6fdd8f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8863CU)));
    return target(self, p0);
}

// RVA 0x886EC; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_c87545a64565735a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x886ECU)));
    return target(self, p0);
}

// RVA 0x886EC; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f2472d2dd568d797(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x886ECU)));
    return target(self, p0);
}

// RVA 0x886EC; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_a92156a8661431c2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x886ECU)));
    return target(self, p0);
}

// RVA 0x8879C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_5b2f734ac4ff0636(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8879CU)));
    return target(self, p0);
}

// RVA 0x8879C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_b758861c62232ecb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8879CU)));
    return target(self, p0);
}

// RVA 0x8879C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e7ab2abc0e2d1cc6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8879CU)));
    return target(self, p0);
}

// RVA 0x8884C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_dfdff51d866f95ae(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8884CU)));
    return target(self, p0);
}

// RVA 0x8884C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_32b370ffe93e9fd1(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8884CU)));
    return target(self, p0);
}

// RVA 0x8884C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_5f8678a30ec43486(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8884CU)));
    return target(self, p0);
}

// RVA 0x888FC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_ad027c07e9b26696(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x888FCU)));
    return target(self, p0);
}

// RVA 0x888FC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_8de8a277e05c8e03(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x888FCU)));
    return target(self, p0);
}

// RVA 0x888FC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_4dc27fe1eec8f5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x888FCU)));
    return target(self, p0);
}

// RVA 0x889AC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_e22f24802e5e7e4e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x889ACU)));
    return target(self, p0);
}

// RVA 0x889AC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8cc21b5e658f1f29(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x889ACU)));
    return target(self, p0);
}

// RVA 0x889AC; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_60f2aa4435ad416e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x889ACU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_96238683f8f8888c(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_72ef08d11b29db2d(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_1862f827c1f4a0d4(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1974409e351671eb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_2420c3ab85e7d2f0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88BBC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_78a28e7532c55523(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BBCU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f49a410a6759f924(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c8e2f4cb2d0ce2bb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_9181f072c7739744(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_4db5fe0effdfdd73(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_1b0d7b371b0ea572(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88C6C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_ef18c346eae81993(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C6CU)));
    return target(self, p0);
}

// RVA 0x88D1C; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_42086a3ec4f992a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D1CU)));
    return target(self, p0);
}

// RVA 0x88D1C; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_230a7f9691bd1f05(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D1CU)));
    return target(self, p0);
}

// RVA 0x88D1C; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e6168103d53bd488(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D1CU)));
    return target(self, p0);
}

// RVA 0x88DCC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_42b26c4cbeaaa458(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88DCCU)));
    return target(self, p0);
}

// RVA 0x88DCC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_d49f51994cc871a3(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88DCCU)));
    return target(self, p0);
}

// RVA 0x88DCC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_f6cf74d4f3b19b78(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88DCCU)));
    return target(self, p0);
}

// RVA 0x88E7C; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_b226aba0a2ecacd9(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E7CU)));
    return target(p0);
}

// RVA 0x88E7C; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f90fac910afa29f8(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E7CU)));
    return target(p0);
}

// RVA 0x88E7C; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_035dbbb71c255a81(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E7CU)));
    return target(p0);
}

// RVA 0x88EA8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f05e955141912945(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88EA8U)));
    return target(p0);
}

// RVA 0x88EA8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c6b2c9e461534e1c(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88EA8U)));
    return target(p0);
}

// RVA 0x88EA8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_b5b20eac7cb59125(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88EA8U)));
    return target(p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____20b67f9e1e5f1068(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____0f7b69fca9e11a98(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d9efecea65248a6a(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaa0400a8aab4ea0(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_191872a7264e0436(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x88ED4; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_1565515036ca3226(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88ED4U)));
    return target(self, p0);
}

// RVA 0x8904C; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____9d039373a731c43b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8904CU)));
    return target(self, p0);
}

// RVA 0x8904C; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_a2b7b05773701f41(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8904CU)));
    return target(self, p0);
}

// RVA 0x8904C; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_5eb35ec15440d59b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8904CU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd22d16b4f05ecfc(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_60c66573a3e7c38c(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_7c6cd05ebd363e32(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a9969eb724b0428c(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_313f7c927559edf6(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x891EC; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_fc64fe5f762bb366(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891ECU)));
    return target(self, p0);
}

// RVA 0x89368; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ad97cc3a57d8b43b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89368U)));
    return target(self, p0);
}

// RVA 0x89368; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_776ef893f62a6619(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89368U)));
    return target(self, p0);
}

// RVA 0x89368; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_3a807ddd8ec78cfb(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89368U)));
    return target(self, p0);
}

// RVA 0x89510; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____f513a7ad9b74fc29(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89510U)));
    return target(self, p0);
}

// RVA 0x89510; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____2fb7b654a96ba899(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89510U)));
    return target(self, p0);
}

// RVA 0x89510; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_77226249dd034d8f(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89510U)));
    return target(self, p0);
}

// RVA 0x89688; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____feb9028519762240(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89688U)));
    return target(self, p0);
}

// RVA 0x89688; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ee211f99276acd72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89688U)));
    return target(self, p0);
}

// RVA 0x89688; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2b8117822a111520(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89688U)));
    return target(self, p0);
}

// RVA 0x89828; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_28359b57472bfe35(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89828U)));
    return target(self, p0);
}

// RVA 0x89828; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5900957f82eb5e85(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89828U)));
    return target(self, p0);
}

// RVA 0x89828; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a342a8fb834559d7(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89828U)));
    return target(self, p0);
}

// RVA 0x89828; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_db50e333579b2b85(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89828U)));
    return target(self, p0);
}

// RVA 0x899A4; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d1857c23451ff240(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x899A4U)));
    return target(self, p0);
}

// RVA 0x899A4; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_1c0e166b4a1f610a(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x899A4U)));
    return target(self, p0);
}

// RVA 0x899A4; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2fc414799cfa4080(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x899A4U)));
    return target(self, p0);
}

// RVA 0x89B4C; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____f513a9ad9b74ff8f(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B4CU)));
    return target(self, p0);
}

// RVA 0x89B4C; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____2fb7b854a96babff(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B4CU)));
    return target(self, p0);
}

// RVA 0x89B4C; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_77226049dd034a29(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B4CU)));
    return target(self, p0);
}

// RVA 0x89CD4; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____feb9088519762c72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89CD4U)));
    return target(self, p0);
}

// RVA 0x89CD4; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ee211999276ac340(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89CD4U)));
    return target(self, p0);
}

// RVA 0x89CD4; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2b811d822a111f52(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89CD4U)));
    return target(self, p0);
}

// RVA 0x89E84; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_28359557472bf403(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E84U)));
    return target(self, p0);
}

// RVA 0x89E84; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_59008f7f82eb5453(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E84U)));
    return target(self, p0);
}

// RVA 0x89E84; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a342a6fb83455671(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E84U)));
    return target(self, p0);
}

// RVA 0x89E84; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_db50dd33579b2153(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E84U)));
    return target(self, p0);
}

// RVA 0x8A010; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d1858223451ffc72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A010U)));
    return target(self, p0);
}

// RVA 0x8A010; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_1c0e106b4a1f56d8(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A010U)));
    return target(self, p0);
}

// RVA 0x8A010; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2fc41a799cfa4ab2(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A010U)));
    return target(self, p0);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e05e9415a717f7a7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____4c6ba009240ac198(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____3476a850332b51f7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_bed321db3a80f665(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_37a9f6038cd5e062(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_181f49c3625a867f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2cd329a412836531(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0c774ad6e4d02478(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A1C8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_530ebf321320bd41(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A1C8U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_9204c325d26c6d0b(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_48e0ec9c8429b198(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c729958bc8b62cbb(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_ebd35932fcee0c6d(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_b2c007f7a2b326ba(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_09340bc9d77e2bbb(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2add8feff8471df1(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bd43b99e0254f258(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A244; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_9cd7a8805cfa7381(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A244U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____588ec1caed9fef84(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e58a8d883e326d99(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____50d35146f2822f14(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_c1d0e6846937354e(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_6bcbf0084f8627c7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A2D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fec0e926cd99dcf9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A2D0U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_8a663e448e239ed0(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ffcbabf492c43d99(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_21b711860d73b3c0(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a60e58a3c8650596(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f5c89c97656b31f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_217cfcf92b4a00c0(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A378; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_eeeec57df64343d9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A378U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____588ebfcaed9fec1e(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e58a8f883e3270ff(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____50d34f46f2822bae(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_c1d0e884693738b4(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_6bcbee084f862461(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A424; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fec0eb26cd99e05f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A424U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_8a6644448e23a902(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ffcbadf492c440ff(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_21b717860d73bdf2(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a60e5aa3c86508fc(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f5c87c97656afb9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_217d02f92b4a0af2(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8A4B8; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_eeeec77df643473f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A4B8U)));
    target(self, p0, p1);
}

// RVA 0x8AD44; ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_force_decimal_point(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AD44U)));
    target(self, p0, p1);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____356d7c20675ee691(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b4fee95e8021acd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____6abc83e0ac8471a1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_51ba1fe712cd59b3(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_b9f44426ba8945e2(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_76b8c3dd8d755629(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8AFF0; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_a5c6aef4257ee074(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFF0U)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ca3ad9ae01c9db9d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5e8a050a67257cd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_997ee3c54cae200d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6c26224d15aea43b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_902c673f266d6a1a(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_820a8690eb998d0d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B07C; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bf6310fe2b472f14(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B07CU)));
    return target(self, p0);
}

// RVA 0x8B108; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0469bfa4e74b0728(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B108U)));
    return target(self);
}

// RVA 0x8B478; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e8faf06e2ea0bb57(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B478U)));
    return target(self);
}

// RVA 0x8B880; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8fdb0249e8bde71d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B880U)));
    return target(self);
}

// RVA 0x8BCA0; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_e8a997d8c01190f0(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BCA0U)));
    return target(self);
}

// RVA 0x8BF48; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_484f285a1812d30f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BF48U)));
    return target(self);
}

// RVA 0x8C294; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_cecfb9e8a9de94bd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C294U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1394901b36fc81a9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_c12517ae406a0272(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_cb6c5e9e3ec54b61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_5522fcd14a017371(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f8a6d2662a34438(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C5F8; ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7cdff3f93ddeee91(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C5F8U)));
    return target(self);
}

// RVA 0x8C618; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3621fc2dce9e476f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C618U)));
    return target(self);
}

// RVA 0x8C7A4; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1c1be6f95b6f82f8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C7A4U)));
    return target(self);
}

// RVA 0x8C930; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34c9550853b7eed1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C930U)));
    return target(self);
}

// RVA 0x8CABC; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b488612a3c726c5e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CABCU)));
    return target(self);
}

// RVA 0x8CC48; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a5b0ec59ede02e27(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CC48U)));
    return target(self);
}

// RVA 0x8CC48; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_3b70d640e193094d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CC48U)));
    return target(self);
}

// RVA 0x8CDF8; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_bbb55ef774926500(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CDF8U)));
    return target(self);
}

// RVA 0x8CFA8; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e539c9cd94e8787e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CFA8U)));
    return target(self);
}

// RVA 0x8D158; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaaaa01129b943ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D158U)));
    return target(self);
}

// RVA 0x8D4EC; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d4219b11b60f4721(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D4ECU)));
    return target(self);
}

// RVA 0x8D894; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b55a752362834e1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D894U)));
    return target(self);
}

// RVA 0x8DC2C; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_008470422e440596(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC2CU)));
    return target(self);
}

// RVA 0x8DC2C; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_4bb90a05a337c5fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC2CU)));
    return target(self);
}

// RVA 0x8E018; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_76eaf30fd1e78c59(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E018U)));
    return target(self);
}

// RVA 0x8E41C; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e971ddc6bddc833f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E41CU)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758224a084566f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda79969f17ae53f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811858532d83365(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed41dfee9e7417(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561ef9e53d890c61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E844; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c1d1f36aa01b1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E844U)));
    return target(self);
}

// RVA 0x8E8B0; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4799b8eb52bc660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E8B0U)));
    return target(self);
}

// RVA 0x8E8B0; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf478150a2bf3a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E8B0U)));
    return target(self);
}

// RVA 0x8E8B0; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50100f13ff7f3f40(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E8B0U)));
    return target(self);
}

// RVA 0x8E934; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9b6ccd8f2b5f3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E934U)));
    return target(self);
}

// RVA 0x8E934; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af070a046cff07a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E934U)));
    return target(self);
}

// RVA 0x8E934; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_822689b7775a163d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E934U)));
    return target(self);
}

// RVA 0x8E934; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795702922fda6a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E934U)));
    return target(self);
}

// RVA 0x8E934; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ec51430355aa1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E934U)));
    return target(self);
}

// RVA 0x8E9A4; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7834bb54b660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E9A4U)));
    return target(self);
}

// RVA 0x8E9A4; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dc6598fb39562(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E9A4U)));
    return target(self);
}

// RVA 0x8E9A4; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e9038ad0cba0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E9A4U)));
    return target(self);
}

// RVA 0x8EA2C; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50759b24a08480ea(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EA2CU)));
    return target(self);
}

// RVA 0x8EA2C; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7d269f17b461a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EA2CU)));
    return target(self);
}

// RVA 0x8EA2C; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ba8532d88d74(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EA2CU)));
    return target(self);
}

// RVA 0x8EA2C; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6adfee9eb9c2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EA2CU)));
    return target(self);
}

// RVA 0x8EBF4; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479968eb52bbde1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EBF4U)));
    return target(self);
}

// RVA 0x8EBF4; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf4e8150a2cb1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EBF4U)));
    return target(self);
}

// RVA 0x8EBF4; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104a13ff7fa381(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EBF4U)));
    return target(self);
}

// RVA 0x8EE4C; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9efccd8f316ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE4CU)));
    return target(self);
}

// RVA 0x8EE4C; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0723046cff321e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE4CU)));
    return target(self);
}

// RVA 0x8EE4C; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226aeb7775a551c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE4CU)));
    return target(self);
}

// RVA 0x8EE4C; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795892922fdd11e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE4CU)));
    return target(self);
}

// RVA 0x8F028; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7334bb54ade1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F028U)));
    return target(self);
}

// RVA 0x8F028; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613ddd598fb3bc77(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F028U)));
    return target(self);
}

// RVA 0x8F028; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e4038ad0c321(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F028U)));
    return target(self);
}

// RVA 0x8F298; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____ba235cb8dd897f17(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F298U)));
    return target(self, p0);
}

// RVA 0x8F298; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____017663cca6c800a7(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F298U)));
    return target(self, p0);
}

// RVA 0x8F298; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1dabd672df0baba9(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F298U)));
    return target(self, p0);
}

// RVA 0x8F298; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_92a8f9ce5a3500cf(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F298U)));
    return target(self, p0);
}

// RVA 0x8F348; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____540f3af222e811b4(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F348U)));
    return target(self, p0);
}

// RVA 0x8F348; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ff5e31924b3cc582(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F348U)));
    return target(self, p0);
}

// RVA 0x8F348; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_79b7a6c3bdf76994(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F348U)));
    return target(self, p0);
}

// RVA 0x8F434; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_86d3fe749cc43a3b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F434U)));
    return target(self, p0);
}

// RVA 0x8F434; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_73a00703987b71ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F434U)));
    return target(self, p0);
}

// RVA 0x8F434; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_2b006d78952468d1(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F434U)));
    return target(self, p0);
}

// RVA 0x8F434; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f3845d9bc26d8ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F434U)));
    return target(self, p0);
}

// RVA 0x8F504; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fcc957671ba581b4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F504U)));
    return target(self, p0);
}

// RVA 0x8F504; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_beae0122c3c9833a(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F504U)));
    return target(self, p0);
}

// RVA 0x8F504; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_96e343f933b56ff4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F504U)));
    return target(self, p0);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758e24a0846ad3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c569f17b3003(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811b18532d87e29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6ddfee9ebedb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f0de53d892e5d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c511f36aa5a0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9eaccd8f30e4f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af071e046cff299f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226b5b7775a6101(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795842922fdc89f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ed91430357c9d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F600; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69081c93520e1ecd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F600U)));
    return target(self);
}

// RVA 0x8F6C4; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4798f8eb52bb1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F6C4U)));
    return target(self);
}

// RVA 0x8F6C4; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf538150a2d39e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F6C4U)));
    return target(self);
}

// RVA 0x8F6C4; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104313ff7f979c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F6C4U)));
    return target(self);
}

// RVA 0x8F7A4; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6c34bb54a1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F7A4U)));
    return target(self);
}

// RVA 0x8F7A4; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dd2598fb3a9c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F7A4U)));
    return target(self);
}

// RVA 0x8F7A4; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972dd038ad0b73c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F7A4U)));
    return target(self);
}

// RVA 0x8F884; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5075a924a08498b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F884U)));
    return target(self);
}

// RVA 0x8F884; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c069f17b2784(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F884U)));
    return target(self);
}

// RVA 0x8F884; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ac8532d875aa(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F884U)));
    return target(self);
}

// RVA 0x8F90C; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479848eb52b9f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F90CU)));
    return target(self);
}

// RVA 0x8F90C; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf608150a2e9b5(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F90CU)));
    return target(self);
}

// RVA 0x8F90C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50103813ff7f84eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F90CU)));
    return target(self);
}

// RVA 0x8F9AC; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9ddccd8f2f838(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F9ACU)));
    return target(self);
}

// RVA 0x8F9AC; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0731046cff49e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F9ACU)));
    return target(self);
}

// RVA 0x8F9AC; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226a0b7775a3d52(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F9ACU)));
    return target(self);
}

// RVA 0x8F9AC; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795972922fde8e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F9ACU)));
    return target(self);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_7499ca08009e5bd5(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5ec764324e1835c0(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_e114e0c442ba1fa5(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f7ed091437fff17(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_264c0eb1b4561402(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_1de0c01459587ca5(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FA38; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_7fb059ec976bba00(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA38U)));
    return target(self, p0, p1);
}

// RVA 0x8FAB4; ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_bcfb282c6235b65b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FAB4U)));
    return target(self);
}

// RVA 0x8FAB4; ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ec2e8445ccba0666(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FAB4U)));
    return target(self);
}

// RVA 0x8FAB4; ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_2cd75e605d047e83(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FAB4U)));
    return target(self);
}

// RVA 0x8FBBC; ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_6801cc8718816833(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FBBCU)));
    return target(self);
}

// RVA 0x8FBBC; ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_e1bc3df490befa98(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FBBCU)));
    return target(self);
}

// RVA 0x8FBBC; ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_c58c939d26027493(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FBBCU)));
    return target(self);
}

// RVA 0x8FCC4; ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_8f38b50a5019b1a4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FCC4U)));
    return target(self);
}

// RVA 0x8FCC4; ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_5dbb9425052b7481(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FCC4U)));
    return target(self);
}

// RVA 0x8FCC4; ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_296b388611bb23fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FCC4U)));
    return target(self);
}

// RVA 0x8FDCC; ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_afde21e3b1b8faec(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FDCCU)));
    return target(self);
}

// RVA 0x8FDCC; ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_eec4c45072d8a103(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FDCCU)));
    return target(self);
}

// RVA 0x8FDCC; ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_2d3a57b00318140c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FDCCU)));
    return target(self);
}

// RVA 0x8FF3C; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_dbd260ac6bb0ac2e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF3CU)));
    return target(self);
}

// RVA 0x8FF3C; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_0879a33741b1df37(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF3CU)));
    return target(self);
}

// RVA 0x8FF3C; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_8c56e1644580b356(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF3CU)));
    return target(self);
}

// RVA 0x90078; ?write_string_impl@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter__0c22aa37abeef842(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90078U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x91558; ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91558U)));
    return target(p0);
}

// RVA 0x915A8; ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x915A8U)));
    return target(p0);
}

// RVA 0xA5548; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____4ca5b571d3724d0a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5548U)));
    return target(self);
}

// RVA 0xA5870; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____d87e9ec2f8e34f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5870U)));
    return target(self);
}

// RVA 0xA5C28; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____47c667fb8f67d73a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5C28U)));
    return target(self);
}

// RVA 0xA5F44; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_aa4bf4697381ec96(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5F44U)));
    return target(self);
}

// RVA 0xA61D0; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_2381f711fcb53f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA61D0U)));
    return target(self);
}

// RVA 0xA64F0; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_278258662738dfa6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA64F0U)));
    return target(self);
}

// RVA 0xA6758; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____199455159b850b29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6758U)));
    return target(self);
}

// RVA 0xA6758; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____455da1cc8290b7d9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6758U)));
    return target(self);
}

// RVA 0xA68E4; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____1eb6217245f1593e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA68E4U)));
    return target(self);
}

// RVA 0xA6A70; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c6771d6e76e96a3d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6A70U)));
    return target(self);
}

// RVA 0xA6A70; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ac3fd6ade496fa4d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6A70U)));
    return target(self);
}

// RVA 0xA6C20; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd878f1b8361493e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6C20U)));
    return target(self);
}

// RVA 0xA6DD0; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a8990920bcaa99d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6DD0U)));
    return target(self);
}

// RVA 0xA6DD0; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____40ef75d3596ef4e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6DD0U)));
    return target(self);
}

// RVA 0xA720C; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____22ed356b6ee3b0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA720CU)));
    return target(self);
}

// RVA 0xA765C; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c41d31329db9f68c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA765CU)));
    return target(self);
}

// RVA 0xA765C; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_bc880a72a63bb6fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA765CU)));
    return target(self);
}

// RVA 0xA7A8C; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_01bea314ac53a0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7A8CU)));
    return target(self);
}

// RVA 0xAA5F0; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_4faf0a58a93e43b3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA5F0U)));
    return target(self);
}

// RVA 0xAA66C; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_521a1c40b53dc3ef(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA66CU)));
    return target(self);
}

// RVA 0xAA6E8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_d6823719e55b1e8a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA6E8U)));
    return target(self);
}

// RVA 0xAA764; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_eef8586645fac646(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA764U)));
    return target(self);
}

// RVA 0xAADE0; ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_a05fd78f6d18b345(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAADE0U)));
    return target(self, p0);
}

// RVA 0xAAE1C; ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_31550cb32f5059e9(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAE1CU)));
    return target(self, p0);
}

// RVA 0xAAE58; ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_986fcdb6edb28b08(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAE58U)));
    return target(self, p0);
}

// RVA 0xAAE98; ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_b4481d0b2ba738ac(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAE98U)));
    return target(self, p0);
}

// RVA 0xAAED8; ??R<lambda_010354a0ba624beda16b647d91afbe6e>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_010354a0ba624beda16b647d91afbe6e__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAED8U)));
    return target(self);
}

// RVA 0xAAED8; ??R<lambda_0557a7c4a8c11f342041f9093932102f>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_0557a7c4a8c11f342041f9093932102f__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAED8U)));
    return target(self);
}

// RVA 0xAAED8; ??R<lambda_51fe386bff0e7ee6313a78db88c8dbac>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_51fe386bff0e7ee6313a78db88c8dbac__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAED8U)));
    return target(self);
}

// RVA 0xAAF20; ??R<lambda_4f1e3768719ab1dcfe496ac0e231901d>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_4f1e3768719ab1dcfe496ac0e231901d__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF20U)));
    return target(self);
}

// RVA 0xAAF20; ??R<lambda_941c4bf3aea7f041a92a83121c3e0f82>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_941c4bf3aea7f041a92a83121c3e0f82__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF20U)));
    return target(self);
}

// RVA 0xAAF20; ??R<lambda_a100d704ae63dafb338e20f72ea9fde9>@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool lambda_a100d704ae63dafb338e20f72ea9fde9__operator(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF20U)));
    return target(self);
}

// RVA 0xAAF6C; ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t console_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF6CU)));
    return target(self);
}

// RVA 0xAAF94; ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF94U)));
    return target(self);
}

// RVA 0xAAFD4; ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAFD4U)));
    return target(self);
}

// RVA 0xAB0B4; ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__console_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB0B4U)));
    return target(self);
}

// RVA 0xAB15C; ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB15CU)));
    return target(self);
}

// RVA 0xAB20C; ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_70221c1e317048a6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB20CU)));
    return target(self);
}

// RVA 0xAB30C; ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_7b15f58341b400ca(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB30CU)));
    return target(self);
}

// RVA 0xAB40C; ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_7bf048b91fcdd0b6(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB40CU)));
    return target(self, p0, p1);
}

// RVA 0xAB4DC; ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_82dc3bb5fc3a49ea(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB4DCU)));
    return target(self, p0, p1);
}

// RVA 0xAB5AC; ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_293ef41271d9c3a3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB5ACU)));
    return target(self, p0);
}

// RVA 0xAB61C; ?process_state@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB61CU)));
    return target(self);
}

// RVA 0xAB6B4; ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB6B4U)));
    return target(self);
}

// RVA 0xAB800; ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB800U)));
    return target(self);
}

// RVA 0xAB85C; ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_9d04d71da3d537d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB85CU)));
    return target(self);
}

// RVA 0xAB8B0; ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB8B0U)));
    target(self, p0);
}

// RVA 0xAB8F4; ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB8F4U)));
    target(self, p0);
}

// RVA 0xAF70C; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_0952d770c47a5af503e0a56aa8beec95>@@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEBV<lambda_0952d770c47a5af503e0a56aa8beec95>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_0952d770c47a5af50_c29e1ef275a33471(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF70CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xAF80C; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF80CU)));
    return target(p0, p1);
}

// RVA 0xAF988; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_p_be77f5a12256812e(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF988U)));
    return target(p0, p1);
}

// RVA 0xAFC04; ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFC04U)));
    return target(self);
}

// RVA 0xB5F5C; ??$__crt_time_is_leap_year@J@@YA_NJ@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_long(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5F5CU)));
    return target(p0);
}

// RVA 0xB7F20; ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_char__set_variable_in_environment_nolock_char____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7F20U)));
    return target(p0, p1);
}

// RVA 0xB7F30; ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_wchar_t__set_variable_in_environment_nolock_wchar_t____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7F30U)));
    return target(p0, p1);
}

// RVA 0xC1A58; ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffe_2bda7495da2fa8fc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC1A58U)));
    return target(p0);
}

} // namespace windissect_calls
