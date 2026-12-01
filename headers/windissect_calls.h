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
if (live_timestamp != 1646196402U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "a4572639e2c5708e131f4091efc02fa29623faed9b96411e7b0975705375ab96"; }

// RVA 0x14A8; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2041ce06a1e8f3a7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A8U)));
    return target(self, p0);
}

// RVA 0x14A8; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_084d71fdbdbca8b7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A8U)));
    return target(self, p0);
}

// RVA 0x16B8; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561efee53d8914e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B8U)));
    return target(self);
}

// RVA 0x1CE8; ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* formatting_buffer_scratch_data_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE8U)));
    return target(self);
}

// RVA 0x1F14; ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a01fda862adde63a(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F14U)));
    return target(self, p0, p1);
}

// RVA 0x1F98; ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__0d3ab4738a1ae7da(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F98U)));
    return target(self);
}

// RVA 0x1FF8; ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__c360ea376260b4c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FF8U)));
    return target(self);
}

// RVA 0x204C; ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204CU)));
    return target(self);
}

// RVA 0x215C; ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x215CU)));
    target(self);
}

// RVA 0x21C0; ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C0U)));
    return target(self);
}

// RVA 0x2408; ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2408U)));
    return target(self);
}

// RVA 0x2C4C; ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C4CU)));
    target(self, p0);
}

// RVA 0x2C8C; ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C8CU)));
    return target(self);
}

// RVA 0x2CCC; ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CCCU)));
    return target(self);
}

// RVA 0x2D10; ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void string_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D10U)));
    target(self, p0);
}

// RVA 0x2D3C; ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t string_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D3CU)));
    return target(self);
}

// RVA 0x2FCC; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1513c1b0f1094abb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FCCU)));
    return target(self);
}

// RVA 0x4200; ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_6644d16f04d889d2(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4200U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x44CC; ?release@?$__crt_unique_heap_ptr@DU__crt_internal_free_policy@@@@QEAAXXZ; PDB internal.
inline void crt_unique_heap_ptr_char__struct___crt_internal_free_policy__release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44CCU)));
    target(self);
}

// RVA 0x46A4; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__string_output_adapter_ch_f4af5df737e8c9a1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46A4U)));
    return target(self);
}

// RVA 0x46A4; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_5e02708f5923a931(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46A4U)));
    return target(self);
}

// RVA 0x46C8; ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t__b54a558afefc5ec5(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46C8U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x46C8; ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t__ccf9304c580d7fc1(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46C8U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54E0; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4edc14303581b6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E0U)));
    return target(self);
}

// RVA 0x555C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e4e86ec8b5fea1b5(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x555CU)));
    target(self, p0, p1, p2);
}

// RVA 0x55F8; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e5e9322fe122c791(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F8U)));
    return target(self, p0, p1);
}

// RVA 0x5714; ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_4446b5ee98be1587(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5714U)));
    return target(self, p0);
}

// RVA 0x57FC; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bb6925da5b25b762(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57FCU)));
    return target(self);
}

// RVA 0x5A3C; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_b6e31e2f400bc97c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A3CU)));
    return target(self);
}

// RVA 0x5C34; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f10e53d893376(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C34U)));
    return target(self);
}

// RVA 0x5CA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_983e42fb0d553575(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x5CA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_905c05c6946c0705(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x5D34; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_5e20b10079193451(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D34U)));
    return target(self, p0, p1);
}

// RVA 0x5E08; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_deb4f7a7c4b0f947(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E08U)));
    return target(self, p0);
}

// RVA 0x5E7C; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2f0bc66a9a8e1f22(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E7CU)));
    return target(self);
}

// RVA 0x60A4; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_88b56241306fff7b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60A4U)));
    return target(self);
}

// RVA 0x6110; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_82c77bb3554aa33c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6110U)));
    return target(self);
}

// RVA 0x63EC; ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAH1@Z; PDB internal.
inline void string_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63ECU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x64A4; ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A4U)));
    return target(self, p0, p1);
}

// RVA 0x64F4; ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAH1@Z; PDB internal.
inline void string_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x6764; ??$wrapped_invoke@P6AHXZ$$$VH@__crt_state_management@@YAHP6AHXZ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void___int(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6764U)));
    return target(self, p0);
}

// RVA 0x67C4; ??$wrapped_invoke@P6APEBGXZ$$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___u_e4af1f1e61792688(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C4U)));
    return target(self, p0);
}

// RVA 0x6834; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char_______291e9e982880ff56(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6834U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6B5C; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t______5a0758a4fe544ff0(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B5CU)));
    return target(self, p0, p1);
}

// RVA 0x6BE4; ??$wrapped_invoke@P6AIXZ$$$VI@__crt_state_management@@YAIP6AIXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE4U)));
    return target(self, p0);
}

// RVA 0x6C44; ??$wrapped_invoke@P6APEAPEA_WXZ$$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C44U)));
    return target(self, p0);
}

// RVA 0x6CF0; ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int____627b52342a868cbe(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF0U)));
    return target(self, p0, p1);
}

// RVA 0x8CA0; ??$?RV<lambda_72d1df2b273a38828b1ce30cbf4cdab5>@@AEAV<lambda_876a65b173b8412d3a47c70a915b0cf4>@@V<lambda_41932305e351933ebe8f8be3ed8bb5dc>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_72d1df2b273a38828b1ce30cbf4cdab5>@@AEAV<lambda_876a65b173b8412d3a47c70a915b0cf4>@@$$QEAV<lambda_41932305e351933ebe8f8be3ed8bb5dc>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_72d1df2b273a38828b1ce30cbf4_5b5cd09e2ce0c52f(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x8D10; ??$?RV<lambda_fb3a7dec4e47f37f22dae91bb15c9095>@@AEAV<lambda_698284760c8add0bfb0756c19673e34b>@@V<lambda_dfb8eca1e75fef3034a8fb18dd509707>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_fb3a7dec4e47f37f22dae91bb15c9095>@@AEAV<lambda_698284760c8add0bfb0756c19673e34b>@@$$QEAV<lambda_dfb8eca1e75fef3034a8fb18dd509707>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_fb3a7dec4e47f37f22dae91bb15_813f898412c7aac3(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D10U)));
    target(self, p0, p1, p2);
}

// RVA 0x8F10; ??$?RV<lambda_46352004c1216016012b18bd6f87e700>@@AEAV<lambda_3bd07e1a1191394380780325891bf33f>@@V<lambda_334532d3f185bcaa59b5be82d7d22bff>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_46352004c1216016012b18bd6f87e700>@@AEAV<lambda_3bd07e1a1191394380780325891bf33f>@@$$QEAV<lambda_334532d3f185bcaa59b5be82d7d22bff>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_46352004c1216016012b18bd6f8_12543ffbf4079c2a(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F10U)));
    target(self, p0, p1, p2);
}

// RVA 0x8FA0; ??$?RV<lambda_5e887d1dcbef67a5eb4283622ba103bf>@@AEAV<lambda_4466841279450cc726390878d4a41900>@@V<lambda_341c25c0346d94847f1f3c463c57e077>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_5e887d1dcbef67a5eb4283622ba103bf>@@AEAV<lambda_4466841279450cc726390878d4a41900>@@$$QEAV<lambda_341c25c0346d94847f1f3c463c57e077>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_5e887d1dcbef67a5eb4283622ba_fdd722a4fc4a8934(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x916C; ??$?RV<lambda_d67e8342c384adda8f857579ab50b2ae>@@AEAV<lambda_30712929f77e709619002f448b6a9510>@@V<lambda_4525336fd7e478d965fb7ca7a337cad8>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_d67e8342c384adda8f857579ab50b2ae>@@AEAV<lambda_30712929f77e709619002f448b6a9510>@@$$QEAV<lambda_4525336fd7e478d965fb7ca7a337cad8>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_d67e8342c384adda8f857579ab5_e50193eb9cea03b0(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x916CU)));
    target(self, p0, p1, p2);
}

// RVA 0x91D0; ??$?RV<lambda_5df02c53a8f32f81fd64e5bbb78039f1>@@AEAV<lambda_2af78c5f5901b1372d98f9ab3177dfa6>@@AEAV<lambda_f51fe5fd7c79a33db34fc9310f277369>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_5df02c53a8f32f81fd64e5bbb78039f1>@@AEAV<lambda_2af78c5f5901b1372d98f9ab3177dfa6>@@AEAV<lambda_f51fe5fd7c79a33db34fc9310f277369>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_5df02c53a8f32f81fd64e5bbb78_b8e33e7d95c75b22(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91D0U)));
    target(self, p0, p1, p2);
}

// RVA 0x9200; ??$?RV<lambda_99476a1ad63dd22509b5d3e65b0ffc95>@@AEAV<lambda_ad1ced32f4ac17aa236e5ef05d6b3b7c>@@V<lambda_f7424dd8d45958661754dc4f2697e9c3>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_99476a1ad63dd22509b5d3e65b0ffc95>@@AEAV<lambda_ad1ced32f4ac17aa236e5ef05d6b3b7c>@@$$QEAV<lambda_f7424dd8d45958661754dc4f2697e9c3>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_99476a1ad63dd22509b5d3e65b0_ac6c6e9ad30ee686(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9200U)));
    target(self, p0, p1, p2);
}

// RVA 0x9EA0; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____i_0ce1decb4ca41c3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F2C; ??$?RV<lambda_e24bbb7b643b32fcea6fa61b31d4c984>@@AEAV<lambda_275893d493268fdec8709772e3fcec0e>@@V<lambda_9d71df4d7cf3f480f8d633942495c3b0>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_e24bbb7b643b32fcea6fa61b31d4c984>@@AEAV<lambda_275893d493268fdec8709772e3fcec0e>@@$$QEAV<lambda_9d71df4d7cf3f480f8d633942495c3b0>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_e24bbb7b643b32fcea6fa61b31d4_13342c2360653634(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F2CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9FA0; ??$?RV<lambda_b8c45f8f788dd370798f47cfe8ac3a86>@@AEAV<lambda_4e60a939b0d047cfe11ddc22648dfba9>@@V<lambda_332c3edc96d0294ec56c57d38c1cdfd5>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_b8c45f8f788dd370798f47cfe8ac3a86>@@AEAV<lambda_4e60a939b0d047cfe11ddc22648dfba9>@@$$QEAV<lambda_332c3edc96d0294ec56c57d38c1cdfd5>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_b8c45f8f788dd370798f47cfe8ac_7a46edc76350be98(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA290; ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA290U)));
    target(self, p0, p1);
}

// RVA 0xA480; ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_87efda999b6f9dc0(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA480U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA4D0; ?enter_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_enter_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4D0U)));
    target(self);
}

// RVA 0xA530; ?leave_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_leave_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA530U)));
    target(self);
}

// RVA 0xA58C; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2427433293520d81(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA58CU)));
    return target(self, p0, p1);
}

// RVA 0xA650; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_44dd916572927cf2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA650U)));
    return target(self);
}

// RVA 0xAB84; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_887f0d3b6abd03eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB84U)));
    return target(self);
}

// RVA 0xAF4C; ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__bc5c249dbebd1ef6(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF4CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xD78C; ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node____39eca0e1551bece4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD78CU)));
    target(self, p0, p1);
}

// RVA 0xD7D0; ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_f5d0575b7f37213c(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD7D0U)));
    target(self, p0, p1);
}

// RVA 0xE508; ?initialize@?$dual_state_global@J@__crt_state_management@@QEAAXJ@Z; PDB internal.
inline void dual_state_global_long__initialize(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE508U)));
    target(self, p0);
}

// RVA 0x11DF4; ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_9008b3e27a0b0c9e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11DF4U)));
    target(self, p0, p1, p2);
}

// RVA 0x12AE0; ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12AE0U)));
    return target(self, p0, p1);
}

// RVA 0x13DD4; ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int___int__int(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13DD4U)));
    return target(self, p0, p1);
}

// RVA 0x13F1C; ??$wrapped_invoke@P6APEAUlconv@@XZ$$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13F1CU)));
    return target(self, p0);
}

// RVA 0x13F64; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___e1f8225f46045d88(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13F64U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x14024; ??$wrapped_invoke@P6APEADXZ$$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14024U)));
    return target(self, p0);
}

// RVA 0x14024; ??$wrapped_invoke@P6APEAXXZ$$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void___void(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14024U)));
    return target(self, p0);
}

// RVA 0x14024; ??$wrapped_invoke@P6APEA_WXZ$$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14024U)));
    return target(self, p0);
}

// RVA 0x14198; ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float___float__float(void* self, void* p0, float p1) {
    using Fn = float (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14198U)));
    return target(self, p0, p1);
}

// RVA 0x14198; ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double___double__double(void* self, void* p0, double p1) {
    using Fn = double (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14198U)));
    return target(self, p0, p1);
}

// RVA 0x14278; ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wch_24911fee2fda37ce(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14278U)));
    return target(self, p0, p1);
}

// RVA 0x2B568; ?_GetEstablisherFrame@@YAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z; PDB internal.
[[nodiscard]] inline void* global__GetEstablisherFrame(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B568U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2B63C; ?_GetRangeOfTrysToCheck@@YAPEBU_s_TryBlockMapEntry@@PEA_KPEBU_s_FuncInfo@@HHPEAI2PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline const void* global__GetRangeOfTrysToCheck(void* p0, const void* p1, std::int32_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = const void* (*)(void*, const void*, std::int32_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B63CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2B76C; ?__FrameUnwindToEmptyState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
inline void global___FrameUnwindToEmptyState(void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B76CU)));
    target(p0, p1, p2);
}

// RVA 0x2B804; ?__SehTransFilter@@YAHPEAU_EXCEPTION_POINTERS@@PEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___SehTransFilter(void* p0, void* p1, void* p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B804U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2C784; ?_CallMemberFunction0@@YAXPEAXP6AX0@Z@Z; PDB internal.
inline void global__CallMemberFunction0(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C784U)));
    target(p0, p1);
}

// RVA 0x2C790; ?_CallMemberFunction1@@YAXPEAXP6AX0@Z0@Z; PDB internal.
inline void global__CallMemberFunction1(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C790U)));
    target(p0, p1, p2);
}

// RVA 0x2C7A0; ?_CallMemberFunction2@@YAXPEAXP6AX0@Z0H@Z; PDB internal.
inline void global__CallMemberFunction2(void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C7A0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x2EB50; ??4DName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB50U)));
    return target(self, p0);
}

// RVA 0x2EC28; ??BUnDecorator@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* UnDecorator_operator_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC28U)));
    return target(self);
}

// RVA 0x2EE44; ??YDName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EE44U)));
    return target(self, p0);
}

// RVA 0x2EE8C; ??YDName@@QEAAAEAV0@D@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_3(void* self, std::int8_t p0) {
    using Fn = void* (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EE8CU)));
    return target(self, p0);
}

// RVA 0x2EF18; ??YDName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_4(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EF18U)));
    return target(self, p0);
}

// RVA 0x2EFF4; ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z; PDB internal.
[[nodiscard]] inline void* Replicator_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EFF4U)));
    return target(self, p0);
}

// RVA 0x2F058; ?append@DName@@AEAAXPEAVDNameNode@@@Z; PDB internal.
inline void DName_append(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F058U)));
    target(self, p0);
}

// RVA 0x2FDCC; ?doPchar@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FDCCU)));
    target(self, p0, p1);
}

// RVA 0x31E90; ?getLastChar@DNameStatusNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DNameStatusNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31E90U)));
    return target(self);
}

// RVA 0x31EB0; ?getLastChar@charNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t charNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31EB0U)));
    return target(self);
}

// RVA 0x31EC0; ?getLastChar@pDNameNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pDNameNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31EC0U)));
    return target(self);
}

// RVA 0x31F10; ?getLastChar@pairNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pairNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31F10U)));
    return target(self);
}

// RVA 0x31F70; ?getLastChar@pcharNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pcharNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31F70U)));
    return target(self);
}

// RVA 0x32050; ?getNumberOfDimensions@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getNumberOfDimensions() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32050U)));
    return target();
}

// RVA 0x332B0; ?getString@DName@@QEBAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* DName_getString(const void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x332B0U)));
    return target(self, p0, p1);
}

// RVA 0x33370; ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* DNameStatusNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33370U)));
    return target(self, p0, p1);
}

// RVA 0x333C0; ?getString@charNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* charNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333C0U)));
    return target(self, p0, p1);
}

// RVA 0x333E0; ?getString@pDNameNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pDNameNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333E0U)));
    return target(self, p0, p1);
}

// RVA 0x33450; ?getString@pairNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pairNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33450U)));
    return target(self, p0, p1);
}

// RVA 0x334E0; ?getString@pcharNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pcharNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x334E0U)));
    return target(self, p0, p1);
}

// RVA 0x33F20; ?getTypeEncoding@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getTypeEncoding() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F20U)));
    return target();
}

// RVA 0x34880; ?length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34880U)));
    return target(self);
}

// RVA 0x34890; ?length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34890U)));
    return target(self);
}

// RVA 0x348A0; ?length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x348A0U)));
    return target(self);
}

// RVA 0x348F0; ?length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x348F0U)));
    return target(self);
}

// RVA 0x34970; ?length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34970U)));
    return target(self);
}

// RVA 0x36024; ?__GetCurrentState@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___GetCurrentState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36024U)));
    return target(p0, p1, p2);
}

// RVA 0x36054; ?__GetUnwindTryBlock@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___GetUnwindTryBlock(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36054U)));
    return target(p0, p1, p2);
}

// RVA 0x36084; ?__SetState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void global___SetState(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36084U)));
    target(p0, p1, p2, p3);
}

// RVA 0x36098; ?__SetUnwindTryBlock@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void global___SetUnwindTryBlock(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36098U)));
    target(p0, p1, p2, p3);
}

// RVA 0x360DC; ?__StateFromControlPc@@YAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___StateFromControlPc(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x360DCU)));
    return target(p0, p1);
}

// RVA 0x36A60; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A60U)));
    target(p0);
}

// RVA 0x37058; ?reset_token_state@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__reset_token_state(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37058U)));
    target(self);
}

// RVA 0x37074; ?reset_token_state@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__reset_token_state(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37074U)));
    target(self);
}

// RVA 0x3F000; ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void c_string_character_source_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F000U)));
    target(self, p0);
}

// RVA 0x3F030; ?release@?$__crt_unique_heap_ptr@DU__crt_public_free_policy@@@@QEAAXXZ; PDB internal.
inline void crt_unique_heap_ptr_char__struct___crt_public_free_policy__release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F030U)));
    target(self);
}

// RVA 0x3F030; ?release@?$__crt_unique_heap_ptr@_WU__crt_internal_free_policy@@@@QEAAXXZ; PDB internal.
inline void crt_unique_heap_ptr_wchar_t__struct___crt_internal_free_policy__release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F030U)));
    target(self);
}

// RVA 0x3F054; ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__stream_output_adapter_char____cto_d98e76453701e693(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F054U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3F054; ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__string_output_adapter_char____cto_ba345ac8b370882d(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F054U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3F0DC; ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F0DCU)));
    return target(self, p0, p1);
}

// RVA 0x3F128; ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float___float__short(void* self, void* p0, float p1) {
    using Fn = std::int16_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F128U)));
    return target(self, p0, p1);
}

// RVA 0x3F174; ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double___double__short(void* self, void* p0, double p1) {
    using Fn = std::int16_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F174U)));
    return target(self, p0, p1);
}

// RVA 0x3F1C0; ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____double_____short_2aa431aaaf7bf134(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F1C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F214; ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____long_double______8a9224d6bb7140be(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F214U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F268; ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F268U)));
    return target(self, p0, p1);
}

// RVA 0x3F2AC; ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F2ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F300; ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F300U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F350; ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____float__long___fl_7342c0e437af443e(void* self, void* p0, void* p1, float p2, std::int32_t p3) {
    using Fn = std::int16_t (*)(void*, void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F350U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3F3B4; ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3B4U)));
    return target(self, p0, p1);
}

// RVA 0x3F3F8; ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F44C; ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F44CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F49C; ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F49CU)));
    return target(self, p0, p1);
}

// RVA 0x3F4E0; ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____short___lo_8cc333dbbba3f0e2(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F534; ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____long___lon_7117f3a4fdf4b188(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F534U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F5E8; ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___936dc5abd550f416(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F5E8U)));
    return target(self, p0, p1);
}

// RVA 0x3F5E8; ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F5E8U)));
    return target(self, p0, p1);
}

// RVA 0x3F63C; ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(void* self, void* p0, std::int32_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F63CU)));
    return target(self, p0, p1);
}

// RVA 0x3F67C; ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf____070d8663327c7a1c(void* self, void* p0, void* p1) {
    using Fn = std::uint16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F67CU)));
    return target(self, p0, p1);
}

// RVA 0x3F6D0; ??$wrapped_invoke@P6AGXZ$$$VG@__crt_state_management@@YAGP6AGXZ@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(void* self, void* p0) {
    using Fn = std::uint16_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F6D0U)));
    return target(self, p0);
}

// RVA 0x3F718; ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___b77ee6d08f146fa4(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F718U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F718; ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___a02ea5cc174259d0(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F718U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F718; ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__cc604eca19ae3586(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F718U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F77C; ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(void* self, void* p0, std::uint8_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F77CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F7CC; ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct__ed9cbcfb569735ac(void* self, void* p0, std::uint8_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F7CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3F82C; ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F82CU)));
    return target(self, p0, p1);
}

// RVA 0x3F880; ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_d152baa10b9e6a8c(void* self, void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F880U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F8E4; ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_62cab274f08b0b72(void* self, void* p0, std::uint16_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F8E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3F944; ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F944U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F9A4; ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F9A4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3FA00; ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_loca_6e152e8e4f1931be(void* self, void* p0, std::int32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3FA5C; ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FAA8; ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FAA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FAF8; ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32_____574cf147da6b24ca(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FAF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FB48; ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64_____71cbcdf6eb84a940(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB48U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FB98; ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__663c143a51716664(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FBE8; ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____i_57daf34415dbc76e(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FBE8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FC38; ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__54eb5fafdee517a6(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FC88; ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____i_ae428b68deb84c52(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FCD8; ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___21c6cf929159002a(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FCD8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3FD9C; ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_2fc1137e06e4ed46(void* self, const void* p0, std::int32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::int32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD9CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3FF14; ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FF14U)));
    return target(self, p0, p1);
}

// RVA 0x3FFB8; ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_po_c6b8d7fc0c2ec9fe(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FFB8; ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__e40228768163c476(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FFB8; ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt__1d9c064c4595672c(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FFB8; ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCE_bc3dc5397d1cb66e(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FFB8; ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_a1f3c185c51e507a(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4007C; ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float___float__int(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4007CU)));
    return target(self, p0, p1);
}

// RVA 0x4007C; ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double___double__int(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4007CU)));
    return target(self, p0, p1);
}

// RVA 0x4007C; ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____float___float__long(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4007CU)));
    return target(self, p0, p1);
}

// RVA 0x4007C; ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____double___double__long(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4007CU)));
    return target(self, p0, p1);
}

// RVA 0x400D0; ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(void* self, void* p0, float p1, float p2) {
    using Fn = std::int32_t (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x400D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40178; ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(void* self, void* p0, double p1, double p2) {
    using Fn = std::int32_t (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40178U)));
    return target(self, p0, p1, p2);
}

// RVA 0x401D4; ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____vo_3e43891549198764(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401D4U)));
    return target(self, p0, p1);
}

// RVA 0x40564; ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40564U)));
    return target(self, p0, p1, p2);
}

// RVA 0x405B4; ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___c_e452dcd9e43a80be(void* self, void* p0, void* p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x405B4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40930; ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40930; ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40930U)));
    return target(self, p0, p1);
}

// RVA 0x40984; ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int____d448ce1c2f5e0a52(void* self, void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40984U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40ABC; ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__i_f3b1cd23537bb1a0(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40ABCU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x40B28; ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int_7f440f0eb6a9deb2(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B28U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x40B94; ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B94U)));
    return target(self, p0, p1);
}

// RVA 0x40BD4; ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_in_6d40731e74c59ab2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40BD4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40C34; ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C34U)));
    return target(self, p0, p1);
}

// RVA 0x40C74; ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C74U)));
    return target(self, p0, p1);
}

// RVA 0x40CB4; ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char__a55dd048acbbabbe(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40CB4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40D14; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40D14U)));
    return target(self, p0, p1);
}

// RVA 0x40D54; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_07cd882a7b4a31a6(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40D54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40DB4; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_a2ef19b9caf06a60(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40DB4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x40E18; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__813633e45de44e62(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40E18U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40E78; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__8afdda2b32e7df4c(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40E78U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x40EDC; ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40EDCU)));
    return target(self, p0, p1);
}

// RVA 0x40F1C; ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wc_e7dc9fac4b79180a(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x410DC; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____a232c078705428ba(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x410DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4112C; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____afe9a91df09da1c2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4112CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4118C; ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4118CU)));
    return target(self, p0, p1);
}

// RVA 0x411CC; ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x411CCU)));
    return target(self, p0, p1);
}

// RVA 0x4120C; ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int__2f161ce63b5526be(void* self, void* p0, void* p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4120CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x412E4; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t____be2601c0c03b30e0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41334; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_co_a0d49d24d3c0c7dc(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41334U)));
    return target(self, p0, p1, p2);
}

// RVA 0x413F8; ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int____ac6f9188202d0ae8(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x413F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41448; ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int____b583d1659374e44a(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41448U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41D40; ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____bfc69f86d75694fe(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41D40; ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const__9d28ee73fcf743d6(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41D40; ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____0b945becd401f9fc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41D40; ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_929d4ef0a928c154(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41E08; ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E08U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41E08; ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wcha_43f5acd4e3e11602(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E08U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41E6C; ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_1aa7c58341b07186(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E6CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x41ED0; ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_809c0a334e9a077e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41ED0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x41FF0; ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt__9fef12cbe5714566(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41FF0; ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_ac7e4d4a72926908(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42040; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_1b69addf0cce42ce(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42090; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_80e548239af819fa(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42090U)));
    return target(self, p0, p1, p2);
}

// RVA 0x420E0; ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_7acfac2bb4b045b6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x420E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42130; ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_57861cbb260bfe5e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42130U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42180; ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_826d9a56b68a3658(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x421D0; ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_3495a0a54b33e296(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42220; ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_398cbbdde29cff88(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42494; ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____c5a11250522a087a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42494U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x42494; ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_f1da65fef877878a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42494U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x42494; ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_97d40f26a51e0382(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42494U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4256C; ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int___18ccb4c315d9bb3e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4256CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x425E4; ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___c_30c2c9d32be2ce6e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x425E4; ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct____321c4379d4a55028(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42634; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_7e5ef3b28a7af128(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42634U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42684; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_63656f8ef4d4873e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42684U)));
    return target(self, p0, p1, p2);
}

// RVA 0x426D4; ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__io_5d4a88c927b246b0(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426D4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42724; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e5c37371904aef42(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42724U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42774; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_d781343666e1426a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42774U)));
    return target(self, p0, p1, p2);
}

// RVA 0x427C4; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e9512720989b838c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x427C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42814; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_c531d82a7bf45026(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42814U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43028; ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___uns_2e735cf52e56c274(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43028U)));
    return target(self, p0, p1);
}

// RVA 0x43028; ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int___int__long(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43028U)));
    return target(self, p0, p1);
}

// RVA 0x43078; ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsi_d9fd605249310252(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43078U)));
    return target(self, p0, p1, p2);
}

// RVA 0x430C4; ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_2f43d34326771342(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x430C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43114; ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____stru_53adc8ded0675c0c(void* self, void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43114U)));
    return target(self, p0, p1);
}

// RVA 0x43154; ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsig_103e4c1ed554ce34(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43154U)));
    return target(self, p0, p1, p2);
}

// RVA 0x431A4; ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_722f235d7b2fef74(void* self, const void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x431A4U)));
    return target(self, p0, p1);
}

// RVA 0x431E4; ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_cc13c53c7950a4c4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x431E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43234; ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43234U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43290; ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43290U)));
    return target(self, p0, p1);
}

// RVA 0x432D0; ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_d87b25ceddedff10(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x432D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43330; ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_29d293283263c158(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43330U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x43394; ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43394U)));
    return target(self, p0, p1);
}

// RVA 0x433D4; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___7998b8a05db560b4(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x433D4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x43438; ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_a48401d49c718098(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43438U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43498; ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_5f56c1875ba63650(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43498U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x434FC; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____559173ff92949640(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x434FCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4355C; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____ccda0e2ce549ef5c(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4355CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x435C0; ??$wrapped_invoke@P6AKXZ$$$VK@__crt_state_management@@YAKP6AKXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x435C0U)));
    return target(self, p0);
}

// RVA 0x435FC; ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___flo_4c5fa98b218c6e10(void* self, void* p0, float p1, std::uint32_t p2) {
    using Fn = float (*)(void*, void*, float, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x435FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x43650; ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(void* self, void* p0, float p1, float p2) {
    using Fn = float (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43650U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43650; ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(void* self, void* p0, double p1, double p2) {
    using Fn = double (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43650U)));
    return target(self, p0, p1, p2);
}

// RVA 0x436B8; ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__float___flo_e4e10b1fc1ccf61c(void* self, void* p0, float p1, float p2, float p3) {
    using Fn = float (*)(void*, void*, float, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x436B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43728; ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____flo_b89bca17a0b567bc(void* self, void* p0, float p1, float p2, void* p3) {
    using Fn = float (*)(void*, void*, float, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43728U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x437E8; ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(void* self, void* p0, float p1, void* p2) {
    using Fn = float (*)(void*, void*, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x437E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4383C; ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int_41d7536632f3ed98(void* self, const void* p0, float p1, const void* p2, std::int32_t p3) {
    using Fn = float (*)(void*, const void*, float, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4383CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x438A0; ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(void* self, const void* p0, const void* p1) {
    using Fn = float (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x438A0U)));
    return target(self, p0, p1);
}

// RVA 0x438EC; ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char________e425da25d0d56082(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x438ECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x43948; ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char______s_edf19ba0e09a0090(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43948U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x439B4; ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__fe27042cc13b82f6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x439B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43A10; ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__7479ef01eb5f9be8(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43A10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43AEC; ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(void* self, void* p0, std::int32_t p1, double p2) {
    using Fn = double (*)(void*, void*, std::int32_t, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43AECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x43B50; ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43B50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43BA8; ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43BA8; ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43BA8; ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43BA8; ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43C0C; ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___d_046962af0be67fda(void* self, void* p0, double p1, std::uint32_t p2) {
    using Fn = double (*)(void*, void*, double, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C0CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x43C60; ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__double___fb73f6fb7f1ae65c(void* self, void* p0, double p1, double p2, double p3) {
    using Fn = double (*)(void*, void*, double, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43D2C; ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43D2CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x43D80; ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_____doubl_a77e7fefb7868666(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43D80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43DD4; ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_const_____9b12a808b2dfdb04(void* self, const void* p0, double p1, const void* p2, std::int32_t p3) {
    using Fn = double (*)(void*, const void*, double, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43DD4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43E38; ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43E38U)));
    return target(self, p0, p1);
}

// RVA 0x43E98; ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______7ad27090e80649dc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43E98U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43F04; ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___c_282930957f0ec9f4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F04U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43F60; ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F60U)));
    return target(self, p0, p1);
}

// RVA 0x43FAC; ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct__1be2522feea4390c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43FACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x441BC; ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__int______9fcc8dca534a16d8(void* self, void* p0, double p1, double p2, void* p3) {
    using Fn = double (*)(void*, void*, double, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x441BCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4426C; ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______122d5234119ddeae(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4426CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x442C8; ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_fb07db07a1496e0a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x442C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44324; ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_430101b5b91898cc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44324U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x444B8; ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int___int__char(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x444B8U)));
    return target(self, p0, p1);
}

// RVA 0x444F8; ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long_b1f518005460d706(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x444F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44558; ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____i_9616579bfb853e0e(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44558U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x445B8; ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____do_878fa319528089d2(void* self, void* p0, double p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x445B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44618; ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int__b7e28ca86023fdca(void* self, void* p0, double p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44618U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x44690; ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self, p0, p1, p2);
}

// RVA 0x446E0; ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iob_39df3e3d2f11be06(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x446E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44740; ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____c_cd0432efaad5930c(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44740U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44794; ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const____ch_a31af320866d5ac0(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44794U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x448B0; ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____stru_6d1e5f834d77a972(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x448B0U)));
    return target(self, p0, p1);
}

// RVA 0x449BC; ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___6bc4161cc848f2fe(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x44A0C; ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e7cfa8e3dcce809e(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44A6C; ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__7aad2d87d64170a6(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44B60; ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___3a378c81702e2398(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44B60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44BB4; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___9572a339850d220e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44BB4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44C18; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___b285e139ab66c25e(void* self, const void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C18U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x44C80; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___49d3b2a08f2597ae(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44D60; ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_86fe4f5aa543f39e(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D60U)));
    return target(self, p0, p1);
}

// RVA 0x44DA4; ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_170f283c8bd7ba2e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44DA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAEXZ$$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAHXZ$$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_int______cdecl____void___int(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAJXZ$$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_long______cdecl____void___long(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAPEADXZ$$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAPEAPEADXZ$$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char__________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EB0; ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EB0U)));
    return target(self, p0);
}

// RVA 0x44EF8; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____a7a4ec5ef384d94a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44F48; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____fc3f0fd81e8a660a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44F48U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44F98; ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_68bc22eb8caf1942(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44F98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44FE8; ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_co_22b2a31d6f5f687e(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44FE8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45038; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_02d31f3eebf84762(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45038U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4509C; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_ff8b54efa0fe5eb2(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4509CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_loc_797c94594c9bba16(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___2db9bd2f6fd02ce2(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_d26ea6724fd9ab54(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_3a0e5a7daacd50ec(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___0d51df96de3a9298(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___c_b67cc1162fcb8e86(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45100; ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__8cb7bf29fb33e66c(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45164; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___77202ec33d193a82(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45164U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x451C8; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___01a7f18e42fe643e(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x451C8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4529C; ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const_8379e7c29a42139e(void* self, const void* p0, const void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4529CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x45474; ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void____un_2e636218538cafea(void* self, const void* p0, const void* p1, void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45474U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x455C4; ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455C4U)));
    return target(self, p0, p1);
}

// RVA 0x45604; ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45604U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x45604; ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___5a7d7027314e0dd2(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45604U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4567C; ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const____45129d7224599a62(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4567CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x456CC; ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int__b2e424dc407c3796(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x456CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4572C; ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar__fef02d6cd27d02e2(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4572CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4578C; ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wcha_567a13fad7c5bb96(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4578CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x457DC; ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struc_7ead0999510a5776(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x457DCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4583C; ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_0e1f1e46b5c74ae8(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4583CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x45948; ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t____0e23c9be3eb1f5fc(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45948U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45A00; ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45A00U)));
    return target(self, p0, p1);
}

// RVA 0x45A44; ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____s_ae30a8435f5e43ba(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45A44U)));
    return target(self, p0, p1);
}

// RVA 0x45A88; ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int_c0eb35c43ae1c6f6(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45A88U)));
    return target(self, p0, p1);
}

// RVA 0x45B94; ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type__502339b2edd797e0(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45B94U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45BE8; ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__80ee574d0d14b89a(void* self, const void* p0, const void* p1, std::uint32_t p2) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45BE8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45C4C; ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____int___int__void(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C4CU)));
    target(self, p0, p1);
}

// RVA 0x45C4C; ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C4CU)));
    target(self, p0, p1);
}

// RVA 0x45C9C; ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int_c78ed9f397aaf03a(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C9CU)));
    target(self, p0, p1, p2);
}

// RVA 0x45CE8; ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45CE8U)));
    target(self, p0, p1);
}

// RVA 0x45D24; ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char_dc3067b8dafa8a04(void* self, void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45D24U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x45D80; ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_e0e6146bc9e09e8e(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45D80U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x45DEC; ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__bc332f247d4bbf36(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45DECU)));
    target(self, p0, p1, p2);
}

// RVA 0x45E38; ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__6b4050665c3a1fb4(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45E38U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x45E94; ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointe_1a1044c76e9013c4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45E94U)));
    target(self, p0, p1);
}

// RVA 0x45ED4; ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45ED4U)));
    target(self, p0, p1);
}

// RVA 0x45F14; ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45F14U)));
    target(self, p0, p1);
}

// RVA 0x45F54; ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45F54U)));
    target(self, p0, p1);
}

// RVA 0x45FA4; ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char______241fb502cd25f418(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45FA4U)));
    target(self, p0, p1, p2);
}

// RVA 0x46054; ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const___ff988c892bb6a3f8(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46054U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x460C0; ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const___fb3aa1262bea9ba6(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x460C0U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x4611C; ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char_b03e625530b8b44e(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4611CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x46188; ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_c_d122afbf8c954344(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46188U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x461E4; ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x461E4U)));
    target(self, p0, p1);
}

// RVA 0x46224; ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t___452f440341b8e8fc(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46224U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x462CC; ??$wrapped_invoke@P6AXXZ$$$VX@__crt_state_management@@YAXP6AXXZ@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void___void(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x462CCU)));
    target(self, p0);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e829c164f36c64ce(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_ffe75bcfcfd8d776(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____i_523f63cadfc880fc(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x465B4; ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x465B4U)));
    return target(self, p0, p1);
}

// RVA 0x474F8; ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_a4736149b19e94fe(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x474F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x474F8; ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_578b1e2eb88b0b3e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x474F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x474F8; ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__9590b9541d5e942a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x474F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47570; ?_sopen@@YAHQEBDHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__sopen(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47570U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x507EC; ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_float(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x507ECU)));
    return target(self);
}

// RVA 0x5082C; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5082CU)));
    target(self, p0, p1);
}

// RVA 0x5088C; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5088CU)));
    target(self, p0, p1);
}

// RVA 0x5098C; ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void c_string_character_source_char__unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5098CU)));
    target(self, p0);
}

// RVA 0x509BC; ?validate@?$c_string_character_source@D@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool c_string_character_source_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x509BCU)));
    return target(self);
}

// RVA 0x509BC; ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x509BCU)));
    return target(self);
}

// RVA 0x50C38; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity_2(void* self, bool p0, void* p1) {
    using Fn = void (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C38U)));
    target(self, p0, p1);
}

// RVA 0x50C68; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero_2(void* self, bool p0, void* p1) {
    using Fn = void (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C68U)));
    target(self, p0, p1);
}

// RVA 0x518F4; ??$is_overflow_condition@K@__crt_strtox@@YA_NIK@Z; PDB internal.
[[nodiscard]] inline bool crt_strtox_is_overflow_condition_unsigned_long(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x518F4U)));
    return target(self, p0, p1);
}

// RVA 0x58ABC; ??$?RV<lambda_0e308ae3f4e2079ab5c1d435b9b509de>@@AEAV<lambda_7782da84102845f317886fb33c221c3c>@@V<lambda_b3e69ff2502564a7009f6e0a7cc8ba24>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_0e308ae3f4e2079ab5c1d435b9b509de>@@AEAV<lambda_7782da84102845f317886fb33c221c3c>@@$$QEAV<lambda_b3e69ff2502564a7009f6e0a7cc8ba24>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_0e308ae3f4e2079ab5c1d435b9b5_59ed89e0cc499e89(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58ABCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x58B70; ??$?RV<lambda_7980fab2c337972dd371d9514cedbe47>@@AEAV<lambda_ee446ce486a888d5d03e5368f8a20023>@@V<lambda_7dfa982bb4212096e694e48324699172>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_7980fab2c337972dd371d9514cedbe47>@@AEAV<lambda_ee446ce486a888d5d03e5368f8a20023>@@$$QEAV<lambda_7dfa982bb4212096e694e48324699172>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_7980fab2c337972dd371d9514ced_9ad5953ebb9f4ab6(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58B70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58C24; ??$?RV<lambda_cda5bbfc6803ffe50d1b5980488c1346>@@AEAV<lambda_2755b83605110439810638066ca3d8cf>@@V<lambda_499355a3bb94b2e1fd7d0d7ac90348f1>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_cda5bbfc6803ffe50d1b5980488c1346>@@AEAV<lambda_2755b83605110439810638066ca3d8cf>@@$$QEAV<lambda_499355a3bb94b2e1fd7d0d7ac90348f1>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_cda5bbfc6803ffe50d1b5980488c_2f7bf801c230b813(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58C24U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58CD8; ??$?RV<lambda_ea456262a28e719ec1e8c3a7cb6c6f4b>@@AEAV<lambda_1e97dae7105e175c293dc81b380c71db>@@V<lambda_d20325d394560dd55ff0bcd7de6956fe>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_ea456262a28e719ec1e8c3a7cb6c6f4b>@@AEAV<lambda_1e97dae7105e175c293dc81b380c71db>@@$$QEAV<lambda_d20325d394560dd55ff0bcd7de6956fe>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_ea456262a28e719ec1e8c3a7cb6c_fbc217b28c0ae34f(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58CD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B69C; ?__acrt_stdio_is_initialized@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_is_initialized() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B69CU)));
    return target();
}

// RVA 0x5B95C; ??$?RV<lambda_630b2aca97f6d20d5b5ea6529ea6b6af>@@AEAV<lambda_af91936f1d075d609f72d9d8cba980af>@@V<lambda_e82fa975f615b5c7c7b0e4d178fdae67>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_630b2aca97f6d20d5b5ea6529ea6b6af>@@AEAV<lambda_af91936f1d075d609f72d9d8cba980af>@@$$QEAV<lambda_e82fa975f615b5c7c7b0e4d178fdae67>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_630b2aca97f6d20d5b5ea6529ea6_cf8e18a2e56f9376(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B95CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E1C8; ??$?RV<lambda_3e0436e1742da57cd73032a8c01babf8>@@AEAV<lambda_b7fb1a997d3ebc0cc0186c5835178808>@@V<lambda_eece23d6871d1810c6784d81edd5a05e>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_3e0436e1742da57cd73032a8c01babf8>@@AEAV<lambda_b7fb1a997d3ebc0cc0186c5835178808>@@$$QEAV<lambda_eece23d6871d1810c6784d81edd5a05e>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_3e0436e1742da57cd73032a8c01_790dcd2dd741c46f(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1C8U)));
    target(self, p0, p1, p2);
}

// RVA 0x5E264; ??$?RV<lambda_9431c60049192bb82166e0947f95a2e9>@@AEAV<lambda_85fa512c59a4d94d4a89f575eefd92a6>@@V<lambda_487febba6ca58d9ce348204d67e1dba3>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_9431c60049192bb82166e0947f95a2e9>@@AEAV<lambda_85fa512c59a4d94d4a89f575eefd92a6>@@$$QEAV<lambda_487febba6ca58d9ce348204d67e1dba3>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_9431c60049192bb82166e0947f9_69203c94c500d3c6(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E264U)));
    target(self, p0, p1, p2);
}

// RVA 0x5E32C; ??$?RV<lambda_ede63489d7330338e618311e15f0c366>@@AEAV<lambda_176e34f99554166dd2fac165c457248c>@@V<lambda_b0463272cb7667df9361a74a62ea8ca5>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_ede63489d7330338e618311e15f0c366>@@AEAV<lambda_176e34f99554166dd2fac165c457248c>@@$$QEAV<lambda_b0463272cb7667df9361a74a62ea8ca5>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_ede63489d7330338e618311e15f_22b37e0274fa07c1(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E32CU)));
    target(self, p0, p1, p2);
}

// RVA 0x5E5AC; ??$?RV<lambda_702c71755a341b84ce26a812eea27a9e>@@AEAV<lambda_1cffa78e445b1da5fba1a2e0e533226f>@@V<lambda_77b15b24eaa4cf6d702b2f4e7ca8df95>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_702c71755a341b84ce26a812eea27a9e>@@AEAV<lambda_1cffa78e445b1da5fba1a2e0e533226f>@@$$QEAV<lambda_77b15b24eaa4cf6d702b2f4e7ca8df95>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_702c71755a341b84ce26a812eea2_6a617b279245d489(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E5ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E920; ??$?RV<lambda_bfedae4ebbf01fab1bb6dcc6a9e276e0>@@AEAV<lambda_2fe9b910cf3cbf4a0ab98a02ba45b3ec>@@V<lambda_237c231691f317818eb88cc1d5d642d6>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_bfedae4ebbf01fab1bb6dcc6a9e276e0>@@AEAV<lambda_2fe9b910cf3cbf4a0ab98a02ba45b3ec>@@$$QEAV<lambda_237c231691f317818eb88cc1d5d642d6>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_bfedae4ebbf01fab1bb6dcc6a9e2_bcf3a738af699718(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5EB64; ??$?RV<lambda_b521505b218e5242e90febf6bfebc422>@@AEAV<lambda_6978c1fb23f02e42e1d9e99668cc68aa>@@V<lambda_314360699dd331753a4119843814e9a7>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_b521505b218e5242e90febf6bfebc422>@@AEAV<lambda_6978c1fb23f02e42e1d9e99668cc68aa>@@$$QEAV<lambda_314360699dd331753a4119843814e9a7>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_b521505b218e5242e90febf6bfeb_9bcf6b2900a3471f(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EB64U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F384; ??$?RV<lambda_35b24ccfd8e4e4b33170ad4ead3086f8>@@AEAV<lambda_418d2a2d1fdd7de1d7aaef1b5ca888a0>@@V<lambda_86602e757f315c6bcbd48cc723d23108>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_35b24ccfd8e4e4b33170ad4ead3086f8>@@AEAV<lambda_418d2a2d1fdd7de1d7aaef1b5ca888a0>@@$$QEAV<lambda_86602e757f315c6bcbd48cc723d23108>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_35b24ccfd8e4e4b33170ad4ead30_3f015f7eaec2ca76(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F384U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66268; ?expand_if_necessary@?$argument_list@D@?A0x5f5c8891@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t argument_list_char__expand_if_necessary(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66268U)));
    return target(self);
}

// RVA 0x66268; ?expand_if_necessary@?$argument_list@_W@?A0x5f5c8891@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t argument_list_wchar_t__expand_if_necessary(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66268U)));
    return target(self);
}

// RVA 0x68B9C; ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_plus(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68B9CU)));
    return target(p0, p1);
}

// RVA 0x68BD0; ?__acrt_stdio_parse_mode_x@@YA_NAEAU__acrt_stdio_stream_mode@@@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_x(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68BD0U)));
    return target(p0);
}

// RVA 0x69140; ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z; PDB internal.
[[nodiscard]] inline bool acrt_stdio_char_traits_char__validate_stream_is_ansi_if_required(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69140U)));
    return target(p0);
}

// RVA 0x699FC; ??$?RV<lambda_a81aa23bb2c9577c1e55b9d0b57d9de4>@@AEAV<lambda_9a20e10065b92b5193c3597a66cba9d4>@@V<lambda_cb3a421ff86d8a5f008440ee6b28fa9c>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a81aa23bb2c9577c1e55b9d0b57d9de4>@@AEAV<lambda_9a20e10065b92b5193c3597a66cba9d4>@@$$QEAV<lambda_cb3a421ff86d8a5f008440ee6b28fa9c>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_a81aa23bb2c9577c1e55b9d0b57d_bdf8a5de1dd80d12(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x699FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6B800; ??$?RV<lambda_33460c761a2fd0112426625c267a43ce>@@AEAV<lambda_64051b05716dd7c405450ad92739bf96>@@V<lambda_86f04418403019f79950d0188666236b>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_33460c761a2fd0112426625c267a43ce>@@AEAV<lambda_64051b05716dd7c405450ad92739bf96>@@$$QEAV<lambda_86f04418403019f79950d0188666236b>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_33460c761a2fd0112426625c267a_e0a17b3404757ac2(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B800U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6B870; ??$?RV<lambda_c01e8233c1997d6cc4b8f1fd672e07e5>@@AEAV<lambda_3a6204444a8bad05601fdaf7664f6f17>@@V<lambda_b6ae1896c9cebd71befa8310523e5efb>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_c01e8233c1997d6cc4b8f1fd672e07e5>@@AEAV<lambda_3a6204444a8bad05601fdaf7664f6f17>@@$$QEAV<lambda_b6ae1896c9cebd71befa8310523e5efb>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_c01e8233c1997d6cc4b8f1fd672e_a8579e81394caeb5(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B870U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F900; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_0d5357399ffbe2c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F900U)));
    return target(self);
}

// RVA 0x6F970; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_dee6286b1b5ba92b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F970U)));
    return target(self);
}

// RVA 0x6F9E0; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ee0355b3fa0e7ece(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F9E0U)));
    return target(self);
}

// RVA 0x6FA50; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__aebbca73d5f1919f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA50U)));
    return target(self);
}

// RVA 0x6FAC0; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_cc615a87eb14904f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FAC0U)));
    return target(self);
}

// RVA 0x6FB30; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_0f1401946dd83bd2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB30U)));
    return target(self);
}

// RVA 0x6FBA0; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__953b99c4f974e981(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FBA0U)));
    return target(self);
}

// RVA 0x6FC10; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__5fb40a5414069656(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC10U)));
    return target(self);
}

// RVA 0x70858; ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_44b505900051d55e(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70858U)));
    return target(self, p0);
}

// RVA 0x7089C; ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_69ed003c86d75c5d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7089CU)));
    return target(self, p0);
}

// RVA 0x708E8; ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ad3495de94d05eb8(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x708E8U)));
    return target(self, p0);
}

// RVA 0x70928; ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a4383e474ccec439(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70928U)));
    return target(self, p0);
}

// RVA 0x70968; ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_7c3a307f75635ef1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70968U)));
    return target(self, p0);
}

// RVA 0x709AC; ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_6666bcfb11c30bb0(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x709ACU)));
    return target(self, p0);
}

// RVA 0x709F8; ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__dcd00540c49c3457(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x709F8U)));
    return target(self, p0);
}

// RVA 0x70A3C; ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__98e533384986ff9c(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A3CU)));
    return target(self, p0);
}

// RVA 0x70D50; ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70D50U)));
    return target(self);
}

// RVA 0x70EBC; ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* scanset_storage_2__data(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70EBCU)));
    return target(self);
}

// RVA 0x70F08; ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F08U)));
    return target(self);
}

// RVA 0x70F48; ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F48U)));
    return target(self);
}

// RVA 0x70F88; ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F88U)));
    return target(self);
}

// RVA 0x70FC8; ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t stream_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70FC8U)));
    return target(self);
}

// RVA 0x70FF0; ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t stream_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70FF0U)));
    return target(self);
}

// RVA 0x7101C; ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t string_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7101CU)));
    return target(self);
}

// RVA 0x71208; ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71208U)));
    return target(self);
}

// RVA 0x71330; ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__string_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71330U)));
    return target(self);
}

// RVA 0x71404; ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71404U)));
    return target(self);
}

// RVA 0x71528; ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_4a69c6ebf55014f9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71528U)));
    return target(self);
}

// RVA 0x71628; ?process_conversion_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_92092cfe3dfacdee(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71628U)));
    return target(self);
}

// RVA 0x71730; ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__517300b5c778ca8b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71730U)));
    return target(self);
}

// RVA 0x71830; ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_c5e1ceca471a26d7(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71830U)));
    return target(self, p0, p1);
}

// RVA 0x718B4; ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_5ec64b502d24a65e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x718B4U)));
    return target(self, p0, p1);
}

// RVA 0x71938; ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__5595728d54aa9c59(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71938U)));
    return target(self, p0, p1);
}

// RVA 0x719BC; ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_9aa20d520bc1abd6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x719BCU)));
    return target(self, p0);
}

// RVA 0x71A28; ?process_literal_character_tchar@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_92daadffedc5038b(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A28U)));
    return target(self, p0);
}

// RVA 0x71AB0; ?process_state@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71AB0U)));
    return target(self);
}

// RVA 0x71CB4; ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CB4U)));
    return target(self);
}

// RVA 0x71D10; ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D10U)));
    return target(self);
}

// RVA 0x71D80; ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__a0b93d0fd2e81e11(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D80U)));
    return target(self);
}

// RVA 0x71DD4; ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71DD4U)));
    return target(self);
}

// RVA 0x71F38; ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71F38U)));
    return target(self);
}

// RVA 0x71FF8; ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FF8U)));
    target(self);
}

// RVA 0x7212C; ?scan_optional_literal_character_trail_bytes_tchar@?$format_string_parser@D@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_literal_character_trail_bytes_tchar(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7212CU)));
    return target(self, p0);
}

// RVA 0x72190; ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72190U)));
    return target(self);
}

// RVA 0x7233C; ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7233CU)));
    return target(self);
}

// RVA 0x72550; ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72550U)));
    target(self);
}

// RVA 0x72550; ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72550U)));
    target(self);
}

// RVA 0x72578; ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool scanset_buffer_wchar_t__test(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72578U)));
    return target(self, p0);
}

// RVA 0x725C0; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x725C0U)));
    target(self, p0);
}

// RVA 0x725F8; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x725F8U)));
    target(self, p0);
}

// RVA 0x72634; ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72634U)));
    target(self, p0);
}

// RVA 0x7266C; ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void stream_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7266CU)));
    target(self, p0);
}

// RVA 0x72690; ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void stream_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72690U)));
    target(self, p0);
}

// RVA 0x726BC; ?validate@?$format_string_parser@D@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x726BCU)));
    return target(self);
}

// RVA 0x72CEC; ??$?RV<lambda_2647abb55a408a205467c4169a724277>@@AEAV<lambda_576477a770bb5ab586b2d9569451c7f7>@@V<lambda_c2b006f504a10a4cf14b9a1fbce2a01e>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_2647abb55a408a205467c4169a724277>@@AEAV<lambda_576477a770bb5ab586b2d9569451c7f7>@@$$QEAV<lambda_c2b006f504a10a4cf14b9a1fbce2a01e>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_2647abb55a408a205467c4169a72_6d06d6f66dfcd41e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x72D5C; ??$?RV<lambda_2b8ba55cb2a29189d70f882b678c7350>@@AEAV<lambda_ab9668973a2a61b07c64846465621f55>@@V<lambda_748afda9c1ab82b4e15f74dcdf75db74>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_2b8ba55cb2a29189d70f882b678c7350>@@AEAV<lambda_ab9668973a2a61b07c64846465621f55>@@$$QEAV<lambda_748afda9c1ab82b4e15f74dcdf75db74>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_2b8ba55cb2a29189d70f882b678c_7a02cd49b0a0d17f(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x72DCC; ??$?RV<lambda_4942f9dcb8a83a0b649775421cdab7f2>@@AEAV<lambda_9fdeb54d99e6c7e515b8c19e0613d470>@@V<lambda_f61bc4569557b8ad96931f67d51af400>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_4942f9dcb8a83a0b649775421cdab7f2>@@AEAV<lambda_9fdeb54d99e6c7e515b8c19e0613d470>@@$$QEAV<lambda_f61bc4569557b8ad96931f67d51af400>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_4942f9dcb8a83a0b649775421cda_4ef495b33c98638d(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72DCCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x72E3C; ??$?RV<lambda_7b91131dde12e1c3dfc74ff76b3f2eac>@@AEAV<lambda_dd75445284c072d0bd3768540cc698fa>@@V<lambda_16bc4ecb55b4718497c16bceaea2ceaf>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_7b91131dde12e1c3dfc74ff76b3f2eac>@@AEAV<lambda_dd75445284c072d0bd3768540cc698fa>@@$$QEAV<lambda_16bc4ecb55b4718497c16bceaea2ceaf>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_7b91131dde12e1c3dfc74ff76b3f_3c844367c57e0ea3(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E3CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x72EAC; ??$?RV<lambda_aa279a7bcb127014629d5b1d62c7325d>@@AEAV<lambda_0a64b6a4deda75c01876f29c44fc5eb3>@@V<lambda_3323e69fbefe9d1a11713e670d47cdfa>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_aa279a7bcb127014629d5b1d62c7325d>@@AEAV<lambda_0a64b6a4deda75c01876f29c44fc5eb3>@@$$QEAV<lambda_3323e69fbefe9d1a11713e670d47cdfa>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_aa279a7bcb127014629d5b1d62c7_91a91a8bc9c5db4a(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72EACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x72F1C; ??$?RV<lambda_c232a0c49490a30f399a8430f51b50ba>@@AEAV<lambda_7b6c652cce95ef5b7c2ff34f92bf0578>@@V<lambda_c415c6f6d9d103d7e93818ef66b8cc8a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_c232a0c49490a30f399a8430f51b50ba>@@AEAV<lambda_7b6c652cce95ef5b7c2ff34f92bf0578>@@$$QEAV<lambda_c415c6f6d9d103d7e93818ef66b8cc8a>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_c232a0c49490a30f399a8430f51b_67b323c2b3dcdbc7(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72F1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x73600; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_230a4eff9ed83e97(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73600U)));
    return target(self, p0);
}

// RVA 0x73600; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ce8d009fb719e80a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73600U)));
    return target(self, p0);
}

// RVA 0x73600; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_66b940953b39c26f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73600U)));
    return target(self, p0);
}

// RVA 0x73694; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_099d5e0eadda5dd6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73694U)));
    return target(self, p0);
}

// RVA 0x73694; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f8daed50695b8c21(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73694U)));
    return target(self, p0);
}

// RVA 0x73694; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_c736f1d3ab1c601e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73694U)));
    return target(self, p0);
}

// RVA 0x73728; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_48200b89fb9b326e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73728U)));
    return target(self, p0);
}

// RVA 0x73728; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_f3047e0329c6330f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73728U)));
    return target(self, p0);
}

// RVA 0x73728; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_6706265de3cc1e0e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73728U)));
    return target(self, p0);
}

// RVA 0x737C0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_f382ea7a7092306f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737C0U)));
    return target(self, p0);
}

// RVA 0x737C0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_d58e3204e18a014a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737C0U)));
    return target(self, p0);
}

// RVA 0x737C0; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_ecc407ff8eda8da7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737C0U)));
    return target(self, p0);
}

// RVA 0x73854; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_7e59f2ac493ceff7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73854U)));
    return target(self, p0);
}

// RVA 0x73854; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_dec5a5fca2b53b48(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73854U)));
    return target(self, p0);
}

// RVA 0x73854; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_490604fce1f3d59f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73854U)));
    return target(self, p0);
}

// RVA 0x738E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_953fcb4f2f453eef(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x738E4U)));
    return target(self, p0);
}

// RVA 0x738E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_b6c3a175e1b8b5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x738E4U)));
    return target(self, p0);
}

// RVA 0x738E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_4e19bc6c8f6fdd8f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x738E4U)));
    return target(self, p0);
}

// RVA 0x73AB0; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_42086a3ec4f992a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73AB0U)));
    return target(self, p0);
}

// RVA 0x73AB0; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_230a7f9691bd1f05(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73AB0U)));
    return target(self, p0);
}

// RVA 0x73AB0; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e6168103d53bd488(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73AB0U)));
    return target(self, p0);
}

// RVA 0x73B44; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_b226aba0a2ecacd9(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B44U)));
    return target(p0);
}

// RVA 0x73B44; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f90fac910afa29f8(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B44U)));
    return target(p0);
}

// RVA 0x73B44; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_035dbbb71c255a81(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B44U)));
    return target(p0);
}

// RVA 0x73B70; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f05e955141912945(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B70U)));
    return target(p0);
}

// RVA 0x73B70; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c6b2c9e461534e1c(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B70U)));
    return target(p0);
}

// RVA 0x73B70; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_b5b20eac7cb59125(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B70U)));
    return target(p0);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____44e25264321f4bb7(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____deb5d1fbaa9299aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____266ab3ed031a4c47(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_70a05685218380a1(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e52d0ea74eab2f78(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e3b0fffd155dbbef(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_3d072438596afc0a(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_053f3232d5092745(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_4ce8ac8f45b019c3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c694d7eebe2f69aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_eaf50c3921f483f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_07bd499e07836709(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_b2d166e565c497f0(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_044d8e90a64080f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73BA0; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_c20eeede4a6f6eea(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    target(self, p0, p1, p2);
}

// RVA 0x73CCC; ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_91ad12e8f275c0b1(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73CCCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x73D34; ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_aa3272cfebf01797(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73D34U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x73D9C; ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_2be54b784904f5da(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73D9CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x746DC; ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_crop_zeroes(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x746DCU)));
    target(self, p0, p1);
}

// RVA 0x74740; ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_force_decimal_point(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74740U)));
    target(self, p0, p1);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____356d7c20675ee691(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b4fee95e8021acd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____6abc83e0ac8471a1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_51ba1fe712cd59b3(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_b9f44426ba8945e2(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_76b8c3dd8d755629(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_ace89df3c0261a67(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_a5c6aef4257ee074(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x748C0; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_6378f0bd0aea55f7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748C0U)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ca3ad9ae01c9db9d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5e8a050a67257cd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_997ee3c54cae200d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6c26224d15aea43b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_902c673f266d6a1a(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_820a8690eb998d0d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x7495C; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bf6310fe2b472f14(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7495CU)));
    return target(self, p0);
}

// RVA 0x749F8; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0469bfa4e74b0728(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x749F8U)));
    return target(self);
}

// RVA 0x74CA4; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e8faf06e2ea0bb57(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74CA4U)));
    return target(self);
}

// RVA 0x74FFC; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5d28150cd4b2f0c2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74FFCU)));
    return target(self);
}

// RVA 0x75294; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8fdb0249e8bde71d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75294U)));
    return target(self);
}

// RVA 0x755DC; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0b71532e965fb6ac(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x755DCU)));
    return target(self);
}

// RVA 0x75868; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_e8a997d8c01190f0(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75868U)));
    return target(self);
}

// RVA 0x75AB8; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_484f285a1812d30f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AB8U)));
    return target(self);
}

// RVA 0x75DC4; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_087c288729990ea6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75DC4U)));
    return target(self);
}

// RVA 0x76000; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_cecfb9e8a9de94bd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76000U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1394901b36fc81a9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_c12517ae406a0272(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_cb6c5e9e3ec54b61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_5522fcd14a017371(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f8a6d2662a34438(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76304; ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7cdff3f93ddeee91(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76304U)));
    return target(self);
}

// RVA 0x76324; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1c1be6f95b6f82f8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76324U)));
    return target(self);
}

// RVA 0x764A8; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3621fc2dce9e476f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x764A8U)));
    return target(self);
}

// RVA 0x764A8; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34c9550853b7eed1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x764A8U)));
    return target(self);
}

// RVA 0x7662C; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b488612a3c726c5e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7662CU)));
    return target(self);
}

// RVA 0x767B0; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8401e81a964fb82b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x767B0U)));
    return target(self);
}

// RVA 0x76934; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_bbb55ef774926500(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76934U)));
    return target(self);
}

// RVA 0x76ADC; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a5b0ec59ede02e27(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76ADCU)));
    return target(self);
}

// RVA 0x76ADC; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_3b70d640e193094d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76ADCU)));
    return target(self);
}

// RVA 0x76C84; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e539c9cd94e8787e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C84U)));
    return target(self);
}

// RVA 0x76E2C; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d4219b11b60f4721(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E2CU)));
    return target(self);
}

// RVA 0x77080; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaaaa01129b943ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77080U)));
    return target(self);
}

// RVA 0x77080; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3091490f2ac3f1a8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77080U)));
    return target(self);
}

// RVA 0x772C0; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b55a752362834e1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x772C0U)));
    return target(self);
}

// RVA 0x77514; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_40606c449e253132(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77514U)));
    return target(self);
}

// RVA 0x77754; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_76eaf30fd1e78c59(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77754U)));
    return target(self);
}

// RVA 0x77A08; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_008470422e440596(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A08U)));
    return target(self);
}

// RVA 0x77A08; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_4bb90a05a337c5fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A08U)));
    return target(self);
}

// RVA 0x77CA4; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e971ddc6bddc833f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CA4U)));
    return target(self);
}

// RVA 0x77F58; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4799b8eb52bc660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F58U)));
    return target(self);
}

// RVA 0x77F58; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf478150a2bf3a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F58U)));
    return target(self);
}

// RVA 0x77F58; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50100f13ff7f3f40(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F58U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9b6ccd8f2b5f3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af070a046cff07a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_822689b7775a163d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795702922fda6a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ec51430355aa1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x78064; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_6907e893520dc671(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78064U)));
    return target(self);
}

// RVA 0x780E8; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479968eb52bbde1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x780E8U)));
    return target(self);
}

// RVA 0x780E8; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf4e8150a2cb1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x780E8U)));
    return target(self);
}

// RVA 0x780E8; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104a13ff7fa381(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x780E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9efccd8f316ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0723046cff321e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226aeb7775a551c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795892922fdd11e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4eca1430356320(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x782E8; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69080d93520e0550(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E8U)));
    return target(self);
}

// RVA 0x7848C; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_86d3fe749cc43a3b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7848CU)));
    return target(self, p0);
}

// RVA 0x7848C; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_73a00703987b71ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7848CU)));
    return target(self, p0);
}

// RVA 0x7848C; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_2b006d78952468d1(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7848CU)));
    return target(self, p0);
}

// RVA 0x7848C; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f3845d9bc26d8ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7848CU)));
    return target(self, p0);
}

// RVA 0x7848C; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_af3a670c1d3ffde5(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7848CU)));
    return target(self, p0);
}

// RVA 0x78538; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5f94267767b108c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78538U)));
    return target(self, p0, p1);
}

// RVA 0x78538; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_a07e66cecd80032e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78538U)));
    return target(self, p0, p1);
}

// RVA 0x78538; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_63e5db008b24bc64(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78538U)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d479837024f28f1f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d78c59349f8b4c4f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34f6ca4f9770fa8d(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5c12e3dec1c5a197(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f4f01df84dc92ec1(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_03e57f3dba35847b(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d896ca37dcd737cb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8ab5bf5743574795(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x786CC; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_d42f090e00829ecb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786CCU)));
    return target(self, p0, p1);
}

// RVA 0x78824; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4798f8eb52bb1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78824U)));
    return target(self);
}

// RVA 0x78824; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf538150a2d39e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78824U)));
    return target(self);
}

// RVA 0x78824; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104313ff7f979c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78824U)));
    return target(self);
}

// RVA 0x78930; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6c34bb54a1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78930U)));
    return target(self);
}

// RVA 0x78930; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dd2598fb3a9c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78930U)));
    return target(self);
}

// RVA 0x78930; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972dd038ad0b73c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78930U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758e24a0846ad3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c569f17b3003(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811b18532d87e29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6ddfee9ebedb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f0de53d892e5d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c511f36aa5a0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9eaccd8f30e4f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af071e046cff299f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226b5b7775a6101(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795842922fdc89f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ed91430357c9d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78A40; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69081c93520e1ecd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A40U)));
    return target(self);
}

// RVA 0x78AD0; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479848eb52b9f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    return target(self);
}

// RVA 0x78AD0; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf608150a2e9b5(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    return target(self);
}

// RVA 0x78AD0; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50103813ff7f84eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    return target(self);
}

// RVA 0x78BF0; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9ddccd8f2f838(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BF0U)));
    return target(self);
}

// RVA 0x78BF0; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0731046cff49e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BF0U)));
    return target(self);
}

// RVA 0x78BF0; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226a0b7775a3d52(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BF0U)));
    return target(self);
}

// RVA 0x78BF0; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795972922fde8e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BF0U)));
    return target(self);
}

// RVA 0x78CB8; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6134bb548f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CB8U)));
    return target(self);
}

// RVA 0x78CB8; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613def598fb3db0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CB8U)));
    return target(self);
}

// RVA 0x78CB8; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972d2038ad0a48b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CB8U)));
    return target(self);
}

// RVA 0x78E10; ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_bcfb282c6235b65b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E10U)));
    return target(self);
}

// RVA 0x78E10; ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ec2e8445ccba0666(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E10U)));
    return target(self);
}

// RVA 0x78E10; ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_2cd75e605d047e83(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E10U)));
    return target(self);
}

// RVA 0x78EFC; ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_6801cc8718816833(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EFCU)));
    return target(self);
}

// RVA 0x78EFC; ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_e1bc3df490befa98(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EFCU)));
    return target(self);
}

// RVA 0x78EFC; ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_c58c939d26027493(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EFCU)));
    return target(self);
}

// RVA 0x78FEC; ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_8f38b50a5019b1a4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78FECU)));
    return target(self);
}

// RVA 0x78FEC; ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_5dbb9425052b7481(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78FECU)));
    return target(self);
}

// RVA 0x78FEC; ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_296b388611bb23fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78FECU)));
    return target(self);
}

// RVA 0x790D8; ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_afde21e3b1b8faec(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x790D8U)));
    return target(self);
}

// RVA 0x790D8; ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_eec4c45072d8a103(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x790D8U)));
    return target(self);
}

// RVA 0x790D8; ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_2d3a57b00318140c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x790D8U)));
    return target(self);
}

// RVA 0x791C8; ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791C8U)));
    return target(self);
}

// RVA 0x79244; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_68b8e4371a2109e6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79244U)));
    return target(self);
}

// RVA 0x79244; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_04c71a8b8e7f89d1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79244U)));
    return target(self);
}

// RVA 0x79244; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_35440de4eee23dc6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79244U)));
    return target(self);
}

// RVA 0x79384; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__console_output_adapter_c_b8c05d0482f8c067(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79384U)));
    return target(self);
}

// RVA 0x79384; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__stream_output_adapter_ch_fd8a67bc1981f6be(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79384U)));
    return target(self);
}

// RVA 0x79384; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapte_289ac7759a24b943(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79384U)));
    return target(self);
}

// RVA 0x79384; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_a282b7a158d01f8c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79384U)));
    return target(self);
}

// RVA 0x793B8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_87ecb48e9df0acc0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793B8U)));
    return target(self);
}

// RVA 0x793B8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_83dd33206d23cfe7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793B8U)));
    return target(self);
}

// RVA 0x793B8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_62d89df525504e58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793B8U)));
    return target(self);
}

// RVA 0x793B8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f21bccf853e3fc9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x793B8U)));
    return target(self);
}

// RVA 0x79448; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_b41abfe5431d03e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79448U)));
    return target(self);
}

// RVA 0x79448; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_d73fa147ffabfab8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79448U)));
    return target(self);
}

// RVA 0x794D8; ?write_character@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z; PDB internal.
inline void stream_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x794D8U)));
    target(self, p0, p1);
}

// RVA 0x79524; ?write_character@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z; PDB internal.
inline void stream_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79524U)));
    target(self, p0, p1);
}

// RVA 0x79574; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_8454d4a30fda64c3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79574U)));
    return target(self, p0);
}

// RVA 0x79574; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_267a24ebdccc393c(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79574U)));
    return target(self, p0);
}

// RVA 0x79574; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1647e8793f410b59(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79574U)));
    return target(self, p0);
}

// RVA 0x7965C; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fc593eb1f32a91a6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7965CU)));
    return target(self, p0);
}

// RVA 0x7965C; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50e4f3af02c42f37(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7965CU)));
    return target(self, p0);
}

// RVA 0x79744; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9c7d5acae025d07b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79744U)));
    return target(self, p0);
}

// RVA 0x79744; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_976588a456511764(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79744U)));
    return target(self, p0);
}

// RVA 0x79744; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a6660ca5d858092d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79744U)));
    return target(self, p0);
}

// RVA 0x79800; ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e3d8c3e067240e86(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79800U)));
    return target(self, p0);
}

// RVA 0x798BC; ?write_string@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAH1@Z; PDB internal.
inline void stream_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x798BCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x79968; ?write_string@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAH1@Z; PDB internal.
inline void stream_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79968U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x79E10; ??$?RV<lambda_25e01c9ba3607ae47bf7ea803dd53646>@@AEAV<lambda_55f9cbce55698c0319f95c01c080475b>@@V<lambda_1e572b46264c157efb34a6cfecbbfc9c>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_25e01c9ba3607ae47bf7ea803dd53646>@@AEAV<lambda_55f9cbce55698c0319f95c01c080475b>@@$$QEAV<lambda_1e572b46264c157efb34a6cfecbbfc9c>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_25e01c9ba3607ae47bf7ea803dd5_70172a3d799027b0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7A100; ??$?RV<lambda_055ea3fc45cdc376d473b135b391c6de>@@AEAV<lambda_c695f53ca71df4e62c0528096d5d0bf6>@@V<lambda_872dedf902327e54f4e2de7ca48e001f>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_055ea3fc45cdc376d473b135b391c6de>@@AEAV<lambda_c695f53ca71df4e62c0528096d5d0bf6>@@$$QEAV<lambda_872dedf902327e54f4e2de7ca48e001f>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_055ea3fc45cdc376d473b135b391_3abb18fde9028bdb(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7A3C4; ??$?RV<lambda_8b90c8310d35b3462fe809c44bbb350d>@@AEAV<lambda_c1ccdfe150d00dafd355d15f2a9edeaa>@@V<lambda_e797892004ba4c0bb152531b9d8c3715>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_8b90c8310d35b3462fe809c44bbb350d>@@AEAV<lambda_c1ccdfe150d00dafd355d15f2a9edeaa>@@$$QEAV<lambda_e797892004ba4c0bb152531b9d8c3715>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_8b90c8310d35b3462fe809c44bbb_9f035338f670bb3d(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A3C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7A458; ??$?RV<lambda_de2bd5109b690b71db464c87b6c83761>@@AEAV<lambda_8ea03a09db101e0db0b7db6a82ea2e08>@@V<lambda_3b4a4bf74de15dcf2afaf2b2b974c2c5>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_de2bd5109b690b71db464c87b6c83761>@@AEAV<lambda_8ea03a09db101e0db0b7db6a82ea2e08>@@$$QEAV<lambda_3b4a4bf74de15dcf2afaf2b2b974c2c5>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_de2bd5109b690b71db464c87b6c8_e3a2200f065715dc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A458U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7A630; ??$?RV<lambda_6f2c97647bbeccbe724a8dd343bdaabf>@@AEAV<lambda_67714c7f1e82b07720a49b9443894f7a>@@V<lambda_a3d460bea45db35ae37c3286e7573de2>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_6f2c97647bbeccbe724a8dd343bdaabf>@@AEAV<lambda_67714c7f1e82b07720a49b9443894f7a>@@$$QEAV<lambda_a3d460bea45db35ae37c3286e7573de2>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_6f2c97647bbeccbe724a8dd343bd_28833e92a9b13f07(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A630U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7B23C; ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B23CU)));
    return target(p0);
}

// RVA 0x7B294; ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B294U)));
    return target(p0);
}

// RVA 0x7DF90; ?__crt_time_is_day_valid@@YA_NHHH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_day_valid(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = bool (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DF90U)));
    return target(p0, p1, p2);
}

// RVA 0x7EA8C; ??$__crt_time_elapsed_leap_years@H@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_time_elapsed_leap_years_int(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EA8CU)));
    return target(p0);
}

// RVA 0x7F8E4; ??$__crt_time_is_leap_year@H@@YA_NH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_int(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F8E4U)));
    return target(p0);
}

// RVA 0x7F8E4; ??$__crt_time_is_leap_year@J@@YA_NJ@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_long(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F8E4U)));
    return target(p0);
}

// RVA 0x946E4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_be04aa4af4aacb7f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946E4U)));
    return target(self, p0);
}

// RVA 0x946E4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_2d296d35855ab204(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946E4U)));
    return target(self, p0);
}

// RVA 0x946E4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_bdeae13bfae2411f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946E4U)));
    return target(self, p0);
}

// RVA 0x9477C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a6d82d33d76f2ec8(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9477CU)));
    return target(self, p0);
}

// RVA 0x9477C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_262babab585e2491(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9477CU)));
    return target(self, p0);
}

// RVA 0x9477C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_d76d169883a6b090(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9477CU)));
    return target(self, p0);
}

// RVA 0x94810; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_9c0e9ec03dec0180(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94810U)));
    return target(self, p0);
}

// RVA 0x94810; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_9a124e5891f6e65f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94810U)));
    return target(self, p0);
}

// RVA 0x94810; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_1b75783930361320(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94810U)));
    return target(self, p0);
}

// RVA 0x948A8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a092e6f88e125fee(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x948A8U)));
    return target(self, p0);
}

// RVA 0x948A8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_a68331a2dc72071b(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x948A8U)));
    return target(self, p0);
}

// RVA 0x948A8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_0498900f28fea0c6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x948A8U)));
    return target(self, p0);
}

// RVA 0x9493C; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_8caefd66e840c1d6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9493CU)));
    return target(self, p0);
}

// RVA 0x9493C; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_555b0bac0ea3a399(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9493CU)));
    return target(self, p0);
}

// RVA 0x9493C; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_635429c65ebca2b6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9493CU)));
    return target(self, p0);
}

// RVA 0x949D4; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_156b219ad8a5fdf2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949D4U)));
    return target(self, p0);
}

// RVA 0x949D4; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e3cd0605180e1dbf(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949D4U)));
    return target(self, p0);
}

// RVA 0x949D4; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_f6874ad48b91c8ca(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949D4U)));
    return target(self, p0);
}

// RVA 0x94A64; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_3c7d5f8d2c40b3f7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94A64U)));
    return target(self, p0);
}

// RVA 0x94A64; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_6a011c5839b461a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94A64U)));
    return target(self, p0);
}

// RVA 0x94A64; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_af231a0e7e945157(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94A64U)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_96238683f8f8888c(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_72ef08d11b29db2d(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_1862f827c1f4a0d4(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1974409e351671eb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_2420c3ab85e7d2f0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94AFC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_78a28e7532c55523(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AFCU)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f49a410a6759f924(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c8e2f4cb2d0ce2bb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_9181f072c7739744(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_4db5fe0effdfdd73(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_1b0d7b371b0ea572(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94B90; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_ef18c346eae81993(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B90U)));
    return target(self, p0);
}

// RVA 0x94C28; ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_cf513b492f3b79b0(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94C28U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x94C80; ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_12ded2bbe57e6eb4(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94C80U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x94E14; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____4ca5b571d3724d0a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94E14U)));
    return target(self);
}

// RVA 0x95094; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____d87e9ec2f8e34f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95094U)));
    return target(self);
}

// RVA 0x953CC; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____47c667fb8f67d73a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x953CCU)));
    return target(self);
}

// RVA 0x95638; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_aa4bf4697381ec96(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95638U)));
    return target(self);
}

// RVA 0x9586C; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_2381f711fcb53f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9586CU)));
    return target(self);
}

// RVA 0x95B5C; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_278258662738dfa6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95B5CU)));
    return target(self);
}

// RVA 0x95D7C; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____1eb6217245f1593e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95D7CU)));
    return target(self);
}

// RVA 0x95F00; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____199455159b850b29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95F00U)));
    return target(self);
}

// RVA 0x95F00; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____455da1cc8290b7d9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95F00U)));
    return target(self);
}

// RVA 0x96084; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd878f1b8361493e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96084U)));
    return target(self);
}

// RVA 0x9622C; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c6771d6e76e96a3d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9622CU)));
    return target(self);
}

// RVA 0x9622C; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ac3fd6ade496fa4d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9622CU)));
    return target(self);
}

// RVA 0x963D4; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____22ed356b6ee3b0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x963D4U)));
    return target(self);
}

// RVA 0x96608; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a8990920bcaa99d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96608U)));
    return target(self);
}

// RVA 0x96608; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____40ef75d3596ef4e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96608U)));
    return target(self);
}

// RVA 0x96824; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_01bea314ac53a0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96824U)));
    return target(self);
}

// RVA 0x96AC0; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c41d31329db9f68c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96AC0U)));
    return target(self);
}

// RVA 0x96AC0; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_bc880a72a63bb6fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96AC0U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758224a084566f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda79969f17ae53f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811858532d83365(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed41dfee9e7417(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561ef9e53d890c61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96D44; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c1d1f36aa01b1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D44U)));
    return target(self);
}

// RVA 0x96DB8; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7834bb54b660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96DB8U)));
    return target(self);
}

// RVA 0x96DB8; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dc6598fb39562(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96DB8U)));
    return target(self);
}

// RVA 0x96DB8; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e9038ad0cba0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96DB8U)));
    return target(self);
}

// RVA 0x96ECC; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50759b24a08480ea(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96ECCU)));
    return target(self);
}

// RVA 0x96ECC; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7d269f17b461a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96ECCU)));
    return target(self);
}

// RVA 0x96ECC; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ba8532d88d74(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96ECCU)));
    return target(self);
}

// RVA 0x96ECC; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6adfee9eb9c2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96ECCU)));
    return target(self);
}

// RVA 0x96ECC; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c421f36aa4090(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96ECCU)));
    return target(self);
}

// RVA 0x97050; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7334bb54ade1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97050U)));
    return target(self);
}

// RVA 0x97050; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613ddd598fb3bc77(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97050U)));
    return target(self);
}

// RVA 0x97050; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e4038ad0c321(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97050U)));
    return target(self);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____ba235cb8dd897f17(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____017663cca6c800a7(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1dabd672df0baba9(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_92a8f9ce5a3500cf(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2ad7e5dcb81993a5(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97274; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_67ca4eb2b4ee0475(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97274U)));
    return target(self, p0);
}

// RVA 0x97320; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____540f3af222e811b4(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97320U)));
    return target(self, p0);
}

// RVA 0x97320; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ff5e31924b3cc582(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97320U)));
    return target(self, p0);
}

// RVA 0x97320; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_79b7a6c3bdf76994(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97320U)));
    return target(self, p0);
}

// RVA 0x97404; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fcc957671ba581b4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97404U)));
    return target(self, p0);
}

// RVA 0x97404; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_beae0122c3c9833a(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97404U)));
    return target(self, p0);
}

// RVA 0x97404; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_96e343f933b56ff4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97404U)));
    return target(self, p0);
}

// RVA 0x97564; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_084e42ec606e78c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97564U)));
    return target(self, p0, p1);
}

// RVA 0x97564; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9168754225c0ec06(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97564U)));
    return target(self, p0, p1);
}

// RVA 0x97564; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_a27d624d15a86304(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97564U)));
    return target(self, p0, p1);
}

// RVA 0x976F8; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5075a924a08498b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976F8U)));
    return target(self);
}

// RVA 0x976F8; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c069f17b2784(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976F8U)));
    return target(self);
}

// RVA 0x976F8; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ac8532d875aa(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976F8U)));
    return target(self);
}

// RVA 0x976F8; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed58dfee9e9b2c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976F8U)));
    return target(self);
}

// RVA 0x976F8; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c341f36aa28c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976F8U)));
    return target(self);
}

// RVA 0x977C4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_dbd260ac6bb0ac2e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977C4U)));
    return target(self);
}

// RVA 0x977C4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_0879a33741b1df37(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977C4U)));
    return target(self);
}

// RVA 0x977C4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_8c56e1644580b356(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977C4U)));
    return target(self);
}

// RVA 0x978FC; ?write_character@?$console_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z; PDB internal.
inline void console_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x978FCU)));
    target(self, p0, p1);
}

// RVA 0x97924; ?write_character@?$console_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z; PDB internal.
inline void console_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97924U)));
    target(self, p0, p1);
}

// RVA 0x97954; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____e4dce0a1d5f60991(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97954U)));
    return target(self, p0);
}

// RVA 0x97954; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b666ee5536a68346(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97954U)));
    return target(self, p0);
}

// RVA 0x97954; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____130626ce21426e41(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97954U)));
    return target(self, p0);
}

// RVA 0x97A28; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d2ae5e5c219a351d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97A28U)));
    return target(self, p0);
}

// RVA 0x97A28; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c642f88b9971f346(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97A28U)));
    return target(self, p0);
}

// RVA 0x97A28; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_1a346eb08a79c22d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97A28U)));
    return target(self, p0);
}

// RVA 0x97AD8; ?write_string@?$console_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAH1@Z; PDB internal.
inline void console_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97AD8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x97B60; ?write_string@?$console_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAH1@Z; PDB internal.
inline void console_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, const void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97B60U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x9A2C8; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_4faf0a58a93e43b3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A2C8U)));
    return target(self);
}

// RVA 0x9A338; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_521a1c40b53dc3ef(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A338U)));
    return target(self);
}

// RVA 0x9A3A8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_d6823719e55b1e8a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A3A8U)));
    return target(self);
}

// RVA 0x9A418; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_eef8586645fac646(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A418U)));
    return target(self);
}

// RVA 0x9AA54; ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_a05fd78f6d18b345(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA54U)));
    return target(self, p0);
}

// RVA 0x9AA94; ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_31550cb32f5059e9(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA94U)));
    return target(self, p0);
}

// RVA 0x9AAD4; ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_986fcdb6edb28b08(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AAD4U)));
    return target(self, p0);
}

// RVA 0x9AB18; ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_b4481d0b2ba738ac(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AB18U)));
    return target(self, p0);
}

// RVA 0x9AC0C; ?get@?$console_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t console_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC0CU)));
    return target(self);
}

// RVA 0x9AC30; ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t console_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC30U)));
    return target(self);
}

// RVA 0x9AC58; ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC58U)));
    return target(self);
}

// RVA 0x9AC98; ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC98U)));
    return target(self);
}

// RVA 0x9AD88; ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__console_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AD88U)));
    return target(self);
}

// RVA 0x9AE88; ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AE88U)));
    return target(self);
}

// RVA 0x9AF88; ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_70221c1e317048a6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AF88U)));
    return target(self);
}

// RVA 0x9B088; ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_7b15f58341b400ca(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B088U)));
    return target(self);
}

// RVA 0x9B188; ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_7bf048b91fcdd0b6(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B188U)));
    return target(self, p0, p1);
}

// RVA 0x9B20C; ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_82dc3bb5fc3a49ea(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B20CU)));
    return target(self, p0, p1);
}

// RVA 0x9B290; ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_293ef41271d9c3a3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B290U)));
    return target(self, p0);
}

// RVA 0x9B3C0; ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B3C0U)));
    return target(self);
}

// RVA 0x9B424; ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_9d04d71da3d537d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B424U)));
    return target(self);
}

// RVA 0x9B478; ?unget@?$console_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void console_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B478U)));
    target(self, p0);
}

// RVA 0x9B49C; ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B49CU)));
    target(self, p0);
}

// RVA 0x9B4DC; ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B4DCU)));
    target(self, p0);
}

// RVA 0x9B518; ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B518U)));
    return target(self);
}

// RVA 0x9B518; ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_w_af30ec3d1c206b1c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B518U)));
    return target(self);
}

// RVA 0x9B518; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B518U)));
    return target(self);
}

// RVA 0x9B518; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B518U)));
    return target(self);
}

// RVA 0x9B518; ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B518U)));
    return target(self);
}

// RVA 0x9D25C; ??$?RV<lambda_5118a789131033a5646699a06bf2b47a>@@AEAV<lambda_6c868b97557875bf03ef8ae33acccf48>@@V<lambda_c7e520e7ba699ee0395251f697dddb81>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_5118a789131033a5646699a06bf2b47a>@@AEAV<lambda_6c868b97557875bf03ef8ae33acccf48>@@$$QEAV<lambda_c7e520e7ba699ee0395251f697dddb81>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_5118a789131033a5646699a06bf2_c5c1a37205742709(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D25CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9D3F0; ??$?RV<lambda_9fda798407f8391327e99fec20084266>@@AEAV<lambda_6e3e78bb6855d1e4040e022c1b427e22>@@V<lambda_5d54a80e00f5dcce6acfc22736ebf0cf>@@@?$__crt_seh_guarded_call@G@@QEAAG$$QEAV<lambda_9fda798407f8391327e99fec20084266>@@AEAV<lambda_6e3e78bb6855d1e4040e022c1b427e22>@@$$QEAV<lambda_5d54a80e00f5dcce6acfc22736ebf0cf>@@@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_seh_guarded_call_unsigned_short__operator___class__lambda_9fda798407f839132_4bece9f30ea7a642(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D3F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9D99C; ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_char__set_variable_in_environment_nolock_char____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D99CU)));
    return target(p0, p1);
}

// RVA 0x9D9AC; ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_wchar_t__set_variable_in_environment_nolock_wchar_t____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9ACU)));
    return target(p0, p1);
}

// RVA 0xA13E4; ??$?RV<lambda_fb01e4b6cb0b58be62120d2a518119ce>@@AEAV<lambda_45edfab556fcff821d8a41c06e3d46c0>@@V<lambda_8a9bf702b7f902ca2f9107a173e0fbe3>@@@?$__crt_seh_guarded_call@_N@@QEAA_N$$QEAV<lambda_fb01e4b6cb0b58be62120d2a518119ce>@@AEAV<lambda_45edfab556fcff821d8a41c06e3d46c0>@@$$QEAV<lambda_8a9bf702b7f902ca2f9107a173e0fbe3>@@@Z; PDB internal.
[[nodiscard]] inline bool crt_seh_guarded_call_bool__operator___class__lambda_fb01e4b6cb0b58be62120d2a518_fc5ec24a04fb5185(void* self, void* p0, void* p1, void* p2) {
    using Fn = bool (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA13E4U)));
    return target(self, p0, p1, p2);
}

} // namespace windissect_calls
