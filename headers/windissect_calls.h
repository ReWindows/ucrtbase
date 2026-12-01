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
if (live_timestamp != 849797018U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "7ee229626b22799faa28cd7c22d4ff2ad0603c17e5f5ee9086fa7cf6483331fb"; }

// RVA 0x1024; ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type__502339b2edd797e0(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1024U)));
    return target(self, p0, p1, p2);
}

// RVA 0x15B4; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t____be2601c0c03b30e0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1724; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_co_a0d49d24d3c0c7dc(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1724U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17D4; ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_a48401d49c718098(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17D4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_int______cdecl____void___int(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_long______cdecl____void___long(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void___void(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x1844; ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___u_e4af1f1e61792688(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1844U)));
    return target(self, p0);
}

// RVA 0x4718; ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void c_string_character_source_char__unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4718U)));
    target(self, p0);
}

// RVA 0x65CC; ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void c_string_character_source_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65CCU)));
    target(self, p0);
}

// RVA 0x66A8; ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a01fda862adde63a(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A8U)));
    return target(self, p0, p1);
}

// RVA 0x6804; ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__c360ea376260b4c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6804U)));
    return target(self);
}

// RVA 0x6B38; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4eca1430356320(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B38U)));
    return target(self);
}

// RVA 0x6B38; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69080d93520e0550(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B38U)));
    return target(self);
}

// RVA 0x6CB0; ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_plus(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB0U)));
    return target(p0, p1);
}

// RVA 0x8BB4; ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void string_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BB4U)));
    target(self, p0);
}

// RVA 0x91D4; ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_crop_zeroes(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91D4U)));
    target(self, p0, p1);
}

// RVA 0x92AC; ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* formatting_buffer_scratch_data_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92ACU)));
    return target(self);
}

// RVA 0x92F0; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561efee53d8914e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92F0U)));
    return target(self);
}

// RVA 0xB590; ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t string_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB590U)));
    return target(self);
}

// RVA 0xB5B8; ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5B8U)));
    return target(self);
}

// RVA 0xC8C0; ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC8C0U)));
    return target(self);
}

// RVA 0xCD14; ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD14U)));
    return target(self);
}

// RVA 0xCDFC; ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCDFCU)));
    target(self);
}

// RVA 0xCEC0; ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__0d3ab4738a1ae7da(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCEC0U)));
    return target(self);
}

// RVA 0x109D0; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_44dd916572927cf2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x109D0U)));
    return target(self);
}

// RVA 0x11D50; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_887f0d3b6abd03eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11D50U)));
    return target(self);
}

// RVA 0x11E90; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2427433293520d81(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11E90U)));
    return target(self, p0, p1);
}

// RVA 0x129F0; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_b6e31e2f400bc97c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x129F0U)));
    return target(self);
}

// RVA 0x12C10; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_82c77bb3554aa33c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12C10U)));
    return target(self);
}

// RVA 0x12E60; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bb6925da5b25b762(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12E60U)));
    return target(self);
}

// RVA 0x13230; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2f0bc66a9a8e1f22(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13230U)));
    return target(self);
}

// RVA 0x13D30; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2041ce06a1e8f3a7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13D30U)));
    return target(self, p0);
}

// RVA 0x14050; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0b71532e965fb6ac(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14050U)));
    return target(self);
}

// RVA 0x142E0; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_40606c449e253132(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x142E0U)));
    return target(self);
}

// RVA 0x14A4C; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_88b56241306fff7b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14A4CU)));
    return target(self);
}

// RVA 0x14B18; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_5e02708f5923a931(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14B18U)));
    return target(self);
}

// RVA 0x15AEC; ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15AECU)));
    return target(self, p0, p1);
}

// RVA 0x15B38; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4edc14303581b6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15B38U)));
    return target(self);
}

// RVA 0x15BEC; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_792e84b3d28f4a35(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15BECU)));
    return target(self, p0);
}

// RVA 0x15E0C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f10e53d893376(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15E0CU)));
    return target(self);
}

// RVA 0x15EB8; ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_2be54b784904f5da(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15EB8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x15F18; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_ace89df3c0261a67(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15F18U)));
    return target(self, p0);
}

// RVA 0x15FD0; ?get@__crt_deferred_errno_cache@@QEAAAEAHXZ; PDB internal.
[[nodiscard]] inline void* crt_deferred_errno_cache_get(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15FD0U)));
    return target(self);
}

// RVA 0x16014; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1513c1b0f1094abb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16014U)));
    return target(self);
}

// RVA 0x1643C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c341f36aa28c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1643CU)));
    return target(self);
}

// RVA 0x1672C; ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1672CU)));
    return target(self, p0, p1);
}

// RVA 0x1677C; ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void string_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1677CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x16820; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f4f01df84dc92ec1(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16820U)));
    return target(self, p0, p1);
}

// RVA 0x16B3C; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8401e81a964fb82b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B3CU)));
    return target(self);
}

// RVA 0x16C38; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_5e20b10079193451(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16C38U)));
    return target(self, p0, p1);
}

// RVA 0x16DF0; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e5e9322fe122c791(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16DF0U)));
    return target(self, p0, p1);
}

// RVA 0x16FFC; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_084d71fdbdbca8b7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FFCU)));
    return target(self, p0);
}

// RVA 0x170B8; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c421f36aa4090(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x170B8U)));
    return target(self);
}

// RVA 0x172F8; ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double___double__int(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x172F8U)));
    return target(self, p0, p1);
}

// RVA 0x172F8; ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____float___float__long(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x172F8U)));
    return target(self, p0, p1);
}

// RVA 0x172F8; ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____double___double__long(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x172F8U)));
    return target(self, p0, p1);
}

// RVA 0x17358; ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float___float__float(void* self, void* p0, float p1) {
    using Fn = float (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17358U)));
    return target(self, p0, p1);
}

// RVA 0x17358; ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double___double__double(void* self, void* p0, double p1) {
    using Fn = double (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17358U)));
    return target(self, p0, p1);
}

// RVA 0x173D4; ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____do_878fa319528089d2(void* self, void* p0, double p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x173D4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x17568; ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17568U)));
    return target(self, p0, p1);
}

// RVA 0x17630; ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17630U)));
    return target(self, p0, p1);
}

// RVA 0x17674; ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____int___int__void(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17674U)));
    target(self, p0, p1);
}

// RVA 0x17724; ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_9008b3e27a0b0c9e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17724U)));
    target(self, p0, p1, p2);
}

// RVA 0x17A88; ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A88U)));
    return target(self, p0, p1);
}

// RVA 0x17A88; ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____i_523f63cadfc880fc(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A88U)));
    return target(self, p0, p1);
}

// RVA 0x17A88; ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A88U)));
    return target(self, p0, p1);
}

// RVA 0x17A88; ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wch_24911fee2fda37ce(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A88U)));
    return target(self, p0, p1);
}

// RVA 0x17B24; ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_fb07db07a1496e0a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17B24U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17B88; ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const__9d28ee73fcf743d6(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17B88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17B88; ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____0b945becd401f9fc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17B88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17B88; ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_87efda999b6f9dc0(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17B88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x18050; ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double___double__short(void* self, void* p0, double p1) {
    using Fn = std::int16_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18050U)));
    return target(self, p0, p1);
}

// RVA 0x182A4; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___77202ec33d193a82(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x182A4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x18398; ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18398U)));
    target(self, p0, p1);
}

// RVA 0x18418; ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18418U)));
    return target(self, p0, p1);
}

// RVA 0x18478; ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18478U)));
    return target(self, p0, p1);
}

// RVA 0x18478; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t______5a0758a4fe544ff0(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18478U)));
    return target(self, p0, p1);
}

// RVA 0x18478; ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18478U)));
    return target(self, p0, p1);
}

// RVA 0x18478; ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18478U)));
    return target(self, p0, p1);
}

// RVA 0x184D0; ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_f5d0575b7f37213c(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x184D0U)));
    target(self, p0, p1);
}

// RVA 0x18510; ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18510U)));
    return target(self, p0, p1);
}

// RVA 0x18550; ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18550U)));
    return target(self, p0, p1);
}

// RVA 0x185CC; ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_578b1e2eb88b0b3e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x185CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x18FC8; ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(void* self, void* p0, float p1, float p2) {
    using Fn = float (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18FC8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x18FC8; ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(void* self, void* p0, double p1, double p2) {
    using Fn = double (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18FC8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x19030; ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____vo_3e43891549198764(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19030U)));
    return target(self, p0, p1);
}

// RVA 0x196E4; ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_97d40f26a51e0382(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x196E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x19860; ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19860U)));
    return target(self, p0, p1);
}

// RVA 0x198D4; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char_______291e9e982880ff56(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x198D4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x19964; ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19964U)));
    target(self, p0, p1);
}

// RVA 0x19A34; ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_d87b25ceddedff10(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19A34U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x19B60; ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node____39eca0e1551bece4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19B60U)));
    target(self, p0, p1);
}

// RVA 0x1A0C0; ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int____627b52342a868cbe(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A0C0U)));
    return target(self, p0, p1);
}

// RVA 0x1A104; ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long_b1f518005460d706(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A104U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1A184; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___e1f8225f46045d88(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A184U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1A21C; ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A21CU)));
    return target(self, p0);
}

// RVA 0x1A2D0; ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__bc5c249dbebd1ef6(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A2D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1A344; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____559173ff92949640(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A344U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1A6BC; ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void___int(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A6BCU)));
    return target(self, p0);
}

// RVA 0x1A6BC; ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A6BCU)));
    return target(self, p0);
}

// RVA 0x1A838; ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A838U)));
    return target(self, p0, p1);
}

// RVA 0x1AAC0; ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AAC0U)));
    return target(self, p0, p1);
}

// RVA 0x1AB20; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____i_0ce1decb4ca41c3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1ABA0; ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int___int__int(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ABA0U)));
    return target(self, p0, p1);
}

// RVA 0x1ABE0; ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___936dc5abd550f416(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ABE0U)));
    return target(self, p0, p1);
}

// RVA 0x1ACE0; ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ACE0U)));
    target(self, p0, p1);
}

// RVA 0x1AD20; ?leave_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_leave_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AD20U)));
    target(self);
}

// RVA 0x1AD90; ?enter_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_enter_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AD90U)));
    target(self);
}

// RVA 0x1AEE0; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____a7a4ec5ef384d94a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AEE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CE44; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE44U)));
    target(self);
}

// RVA 0x1CE44; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE44U)));
    target(self);
}

// RVA 0x1D8C0; ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global___acrt_get_utf8_acp_compatibility_codepage() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D8C0U)));
    return target();
}

// RVA 0x1EF18; ??$__crt_time_is_leap_year@H@@YA_NH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_int(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EF18U)));
    return target(p0);
}

// RVA 0x1EF60; ??$__crt_time_elapsed_leap_years@H@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_time_elapsed_leap_years_int(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EF60U)));
    return target(p0);
}

// RVA 0x1F29C; ??$__crt_interlocked_read@J@@YAJPEDJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_interlocked_read_long(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F29CU)));
    return target(p0);
}

// RVA 0x1F29C; ?__crt_interlocked_read_32@@YAHPEDH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_interlocked_read_32(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F29CU)));
    return target(p0);
}

// RVA 0x2013C; ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2013CU)));
    target(self);
}

// RVA 0x21234; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21234U)));
    target(self);
}

// RVA 0x21234; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21234U)));
    target(self);
}

// RVA 0x2125C; ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2125CU)));
    return target(self);
}

// RVA 0x2232C; ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2232CU)));
    target(self, p0);
}

// RVA 0x22410; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5d28150cd4b2f0c2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22410U)));
    return target(self);
}

// RVA 0x225C0; ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_ND@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__write_character_without_count_update(const void* self, std::int8_t p0) {
    using Fn = bool (*)(const void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x225C0U)));
    return target(self, p0);
}

// RVA 0x225FC; ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_cha_e9787b28d1e43f40(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x225FCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x22680; ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22680U)));
    return target(self);
}

// RVA 0x226A0; ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z; PDB internal.
[[nodiscard]] inline bool acrt_stdio_char_traits_char__validate_stream_is_ansi_if_required(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x226A0U)));
    return target(p0);
}

// RVA 0x22854; ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__stream_output_adapter_char____cto_d98e76453701e693(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22854U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x22854; ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__string_output_adapter_char____cto_ba345ac8b370882d(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22854U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x229B0; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1647e8793f410b59(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x229B0U)));
    return target(self, p0);
}

// RVA 0x22A34; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3091490f2ac3f1a8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22A34U)));
    return target(self);
}

// RVA 0x22BA8; ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_91ad12e8f275c0b1(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22BA8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x22E38; ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__e40228768163c476(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22E38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x22FFC; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5c12e3dec1c5a197(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22FFCU)));
    return target(self, p0, p1);
}

// RVA 0x230D8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e3b0fffd155dbbef(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x230D8U)));
    target(self, p0, p1, p2);
}

// RVA 0x3AFD8; ??$_CallSETranslator@V__FrameHandler3@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@K1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__CallSETranslator_class___FrameHandler3(void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AFD8U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3B030; ?CatchTryBlock@__FrameHandler3@@SAPEBU_s_TryBlockMapEntry@@PEBU_s_FuncInfo@@H@Z; PDB internal.
[[nodiscard]] inline const void* FrameHandler3_CatchTryBlock(const void* p0, std::int32_t p1) {
    using Fn = const void* (*)(const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B030U)));
    return target(p0, p1);
}

// RVA 0x3B08C; ?ExecutionInCatch@__FrameHandler3@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline bool FrameHandler3_ExecutionInCatch(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B08CU)));
    return target(p0, p1);
}

// RVA 0x3B0BC; ?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToEmptyState(void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B0BCU)));
    target(p0, p1, p2);
}

// RVA 0x3B128; ?GetEstablisherFrame@__FrameHandler3@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_GetEstablisherFrame(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B128U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3B35C; ?UnwindNestedFrames@__FrameHandler3@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEBU_s_FuncInfo@@HHPEBU_s_HandlerType@@PEAU_xDISPATCHER_CONTEXT@@E@Z; PDB internal.
inline void FrameHandler3_UnwindNestedFrames(void* p0, void* p1, void* p2, void* p3, void* p4, const void* p5, std::int32_t p6, std::int32_t p7, const void* p8, void* p9, std::uint8_t p10) {
    using Fn = void (*)(void*, void*, void*, void*, void*, const void*, std::int32_t, std::int32_t, const void*, void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B35CU)));
    target(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x3B798; ?_CallMemberFunction0@@YAXQEAX0@Z; PDB internal.
inline void global__CallMemberFunction0(const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B798U)));
    target(p0, p1);
}

// RVA 0x3C448; ??$TypeMatchHelper@V__FrameHandler3@@@@YAHPEBU_s_HandlerType@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TypeMatchHelper_class___FrameHandler3(const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C448U)));
    return target(p0, p1, p2);
}

// RVA 0x3C8F0; ?CxxCallCatchBlock@__FrameHandler3@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_CxxCallCatchBlock(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C8F0U)));
    return target(p0);
}

// RVA 0x3CB70; ?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToState(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB70U)));
    target(p0, p1, p2, p3);
}

// RVA 0x3CD0C; ?GetHandlerSearchState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetHandlerSearchState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CD0CU)));
    return target(p0, p1, p2);
}

// RVA 0x3CF1C; ?_CallMemberFunction1@@YAXQEAX00@Z; PDB internal.
inline void global__CallMemberFunction1(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF1CU)));
    target(p0, p1, p2);
}

// RVA 0x3CF2C; ?_CallMemberFunction2@@YAXQEAX00H@Z; PDB internal.
inline void global__CallMemberFunction2(const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF2CU)));
    target(p0, p1, p2, p3);
}

// RVA 0x3E598; ??4DName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E598U)));
    return target(self, p0);
}

// RVA 0x3E6E0; ??YDName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E6E0U)));
    return target(self, p0);
}

// RVA 0x3E72C; ??YDName@@QEAAAEAV0@D@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_3(void* self, std::int8_t p0) {
    using Fn = void* (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E72CU)));
    return target(self, p0);
}

// RVA 0x3E7B0; ??YDName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_4(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E7B0U)));
    return target(self, p0);
}

// RVA 0x3E8B4; ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z; PDB internal.
[[nodiscard]] inline void* Replicator_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E8B4U)));
    return target(self, p0);
}

// RVA 0x3E924; ?append@DName@@AEAAXPEBVDNameNode@@@Z; PDB internal.
inline void DName_append(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E924U)));
    target(self, p0);
}

// RVA 0x3F710; ?doPchar@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F710U)));
    target(self, p0, p1);
}

// RVA 0x41A10; ?getLastChar@DNameStatusNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DNameStatusNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A10U)));
    return target(self);
}

// RVA 0x41A30; ?getLastChar@charNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t charNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A30U)));
    return target(self);
}

// RVA 0x41A40; ?getLastChar@pDNameNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pDNameNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A40U)));
    return target(self);
}

// RVA 0x41A70; ?getLastChar@pairNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pairNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A70U)));
    return target(self);
}

// RVA 0x41AB0; ?getLastChar@pcharNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pcharNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41AB0U)));
    return target(self);
}

// RVA 0x41C40; ?getNumberOfDimensions@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getNumberOfDimensions() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C40U)));
    return target();
}

// RVA 0x42F8C; ?getString@DName@@QEBAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* DName_getString(const void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42F8CU)));
    return target(self, p0, p1);
}

// RVA 0x43030; ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* DNameStatusNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43030U)));
    return target(self, p0, p1);
}

// RVA 0x43080; ?getString@charNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* charNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43080U)));
    return target(self, p0, p1);
}

// RVA 0x430A0; ?getString@pDNameNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pDNameNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x430A0U)));
    return target(self, p0, p1);
}

// RVA 0x430E0; ?getString@pairNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pairNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x430E0U)));
    return target(self, p0, p1);
}

// RVA 0x43140; ?getString@pcharNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pcharNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43140U)));
    return target(self, p0, p1);
}

// RVA 0x43B9C; ?getTypeEncoding@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getTypeEncoding() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43B9CU)));
    return target();
}

// RVA 0x43F00; ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* UnDecorator_getUndecoratedName(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F00U)));
    return target(self, p0, p1);
}

// RVA 0x44500; ?length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44500U)));
    return target(self);
}

// RVA 0x44510; ?length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44510U)));
    return target(self);
}

// RVA 0x44520; ?length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44520U)));
    return target(self);
}

// RVA 0x44550; ?length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44550U)));
    return target(self);
}

// RVA 0x445B0; ?length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x445B0U)));
    return target(self);
}

// RVA 0x45BD0; ?GetCurrentState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetCurrentState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45BD0U)));
    return target(p0, p1, p2);
}

// RVA 0x45C00; ?GetUnwindTryBlock@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetUnwindTryBlock(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C00U)));
    return target(p0, p1, p2);
}

// RVA 0x45C30; ?SetState@__FrameHandler3@@SAXPEA_KPEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetState(void* p0, const void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C30U)));
    target(p0, p1, p2);
}

// RVA 0x45C44; ?SetUnwindTryBlock@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetUnwindTryBlock(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C44U)));
    target(p0, p1, p2, p3);
}

// RVA 0x45C88; ?StateFromControlPc@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_StateFromControlPc(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C88U)));
    return target(p0, p1);
}

// RVA 0x46A7C; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46A7CU)));
    target(p0);
}

// RVA 0x521E0; ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float___float__short(void* self, void* p0, float p1) {
    using Fn = std::int16_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x521E0U)));
    return target(self, p0, p1);
}

// RVA 0x52278; ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____double_____short_2aa431aaaf7bf134(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52278U)));
    return target(self, p0, p1, p2);
}

// RVA 0x522CC; ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____long_double______8a9224d6bb7140be(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x522CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x52320; ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52320U)));
    return target(self, p0, p1);
}

// RVA 0x52364; ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52364U)));
    return target(self, p0, p1, p2);
}

// RVA 0x523B8; ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x523B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52408; ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____float__long___fl_7342c0e437af443e(void* self, void* p0, void* p1, float p2, std::int32_t p3) {
    using Fn = std::int16_t (*)(void*, void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52408U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5246C; ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5246CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x524C0; ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x524C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52510; ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52510U)));
    return target(self, p0, p1);
}

// RVA 0x52554; ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____short___lo_8cc333dbbba3f0e2(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52554U)));
    return target(self, p0, p1, p2);
}

// RVA 0x525A8; ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____long___lon_7117f3a4fdf4b188(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5265C; ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___b77ee6d08f146fa4(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5265CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5265C; ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___a02ea5cc174259d0(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5265CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5265C; ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__cc604eca19ae3586(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5265CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x526C0; ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(void* self, void* p0, std::int32_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x526C0U)));
    return target(self, p0, p1);
}

// RVA 0x52700; ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf____070d8663327c7a1c(void* self, void* p0, void* p1) {
    using Fn = std::uint16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52700U)));
    return target(self, p0, p1);
}

// RVA 0x52754; ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(void* self, void* p0) {
    using Fn = std::uint16_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52754U)));
    return target(self, p0);
}

// RVA 0x52798; ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52798U)));
    return target(self, p0, p1);
}

// RVA 0x527EC; ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(void* self, void* p0, std::uint8_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x527ECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5283C; ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct__ed9cbcfb569735ac(void* self, void* p0, std::uint8_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5283CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5289C; ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_d152baa10b9e6a8c(void* self, void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5289CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x52900; ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_62cab274f08b0b72(void* self, void* p0, std::uint16_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52900U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52960; ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52960U)));
    return target(self, p0, p1, p2);
}

// RVA 0x529C0; ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52A1C; ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_loca_6e152e8e4f1931be(void* self, void* p0, std::int32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52A78; ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A78U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52AC4; ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52AC4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B14; ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_po_c6b8d7fc0c2ec9fe(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B14; ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt__1d9c064c4595672c(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B14; ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCE_bc3dc5397d1cb66e(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B14; ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_a1f3c185c51e507a(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B74; ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32_____574cf147da6b24ca(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B74U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52BC4; ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64_____71cbcdf6eb84a940(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52BC4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52C14; ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__663c143a51716664(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52C64; ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____i_57daf34415dbc76e(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C64U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52CB4; ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__54eb5fafdee517a6(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52CB4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52D04; ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____i_ae428b68deb84c52(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52D04U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52D54; ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___21c6cf929159002a(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52D54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52DB4; ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_2fc1137e06e4ed46(void* self, const void* p0, std::int32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::int32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52DB4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52E64; ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E64U)));
    return target(self, p0, p1);
}

// RVA 0x52E64; ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___uns_2e735cf52e56c274(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E64U)));
    return target(self, p0, p1);
}

// RVA 0x52E64; ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int___int__long(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E64U)));
    return target(self, p0, p1);
}

// RVA 0x52EB4; ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52EB4U)));
    return target(self, p0, p1);
}

// RVA 0x52F58; ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float___float__int(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52F58U)));
    return target(self, p0, p1);
}

// RVA 0x52FAC; ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(void* self, void* p0, float p1, float p2) {
    using Fn = std::int32_t (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x53008; ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(void* self, void* p0, double p1, double p2) {
    using Fn = std::int32_t (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53008U)));
    return target(self, p0, p1, p2);
}

// RVA 0x530B0; ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____bfc69f86d75694fe(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x530B0; ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_929d4ef0a928c154(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x532E0; ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____c5a11250522a087a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x532E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x532E0; ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_f1da65fef877878a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x532E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5354C; ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5354CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5359C; ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___c_e452dcd9e43a80be(void* self, void* p0, void* p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5359CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5398C; ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int____d448ce1c2f5e0a52(void* self, void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5398CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53AC4; ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__i_f3b1cd23537bb1a0(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53AC4U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x53B30; ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int_7f440f0eb6a9deb2(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53B30U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x53B9C; ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_in_6d40731e74c59ab2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53B9CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53BFC; ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BFCU)));
    return target(self, p0, p1);
}

// RVA 0x53BFC; ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BFCU)));
    return target(self, p0, p1);
}

// RVA 0x53BFC; ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BFCU)));
    return target(self, p0, p1);
}

// RVA 0x53C4C; ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C4CU)));
    return target(self, p0, p1);
}

// RVA 0x53C8C; ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C8CU)));
    return target(self, p0, p1);
}

// RVA 0x53CCC; ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char__a55dd048acbbabbe(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53CCCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53D2C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D2CU)));
    return target(self, p0, p1);
}

// RVA 0x53D6C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_07cd882a7b4a31a6(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53DCC; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_a2ef19b9caf06a60(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DCCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x53E30; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__813633e45de44e62(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53E90; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__8afdda2b32e7df4c(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E90U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x53EF4; ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53EF4U)));
    return target(self, p0, p1);
}

// RVA 0x53F34; ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wc_e7dc9fac4b79180a(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F34U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x540F4; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____a232c078705428ba(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x540F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54144; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____afe9a91df09da1c2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54144U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x541A4; ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x541A4U)));
    return target(self, p0, p1);
}

// RVA 0x541E4; ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x541E4U)));
    return target(self, p0, p1);
}

// RVA 0x54224; ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int__2f161ce63b5526be(void* self, void* p0, void* p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54224U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x542FC; ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int____ac6f9188202d0ae8(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5434C; ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int____b583d1659374e44a(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5434CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x54B64; ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B64U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54B64; ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wcha_43f5acd4e3e11602(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B64U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54BC4; ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_1aa7c58341b07186(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54BC4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54C28; ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_809c0a334e9a077e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54C28U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x54CA0; ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt__9fef12cbe5714566(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54CA0; ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_ac7e4d4a72926908(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54CF0; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_1b69addf0cce42ce(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54D40; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_80e548239af819fa(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54D90; ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_7acfac2bb4b045b6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54D90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54DE0; ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_57861cbb260bfe5e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54DE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54E30; ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_826d9a56b68a3658(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54E80; ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_3495a0a54b33e296(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54ED0; ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_398cbbdde29cff88(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54ED0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x551A8; ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int___18ccb4c315d9bb3e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x551A8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x55220; ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___c_30c2c9d32be2ce6e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55220; ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct____321c4379d4a55028(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55270; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_7e5ef3b28a7af128(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55270U)));
    return target(self, p0, p1, p2);
}

// RVA 0x552C0; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_63656f8ef4d4873e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x552C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55310; ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__io_5d4a88c927b246b0(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55310U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55360; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e5c37371904aef42(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x553B0; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_d781343666e1426a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x553B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55400; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e9512720989b838c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55450; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_c531d82a7bf45026(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55450U)));
    return target(self, p0, p1, p2);
}

// RVA 0x558F0; ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsi_d9fd605249310252(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x558F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5593C; ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_2f43d34326771342(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5593CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5598C; ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____stru_53adc8ded0675c0c(void* self, void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5598CU)));
    return target(self, p0, p1);
}

// RVA 0x559CC; ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsig_103e4c1ed554ce34(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x559CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x55A1C; ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_722f235d7b2fef74(void* self, const void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55A1CU)));
    return target(self, p0, p1);
}

// RVA 0x55A5C; ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_cc13c53c7950a4c4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55A5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x55AAC; ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55AACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55B08; ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_29d293283263c158(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55B08U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x55B6C; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___7998b8a05db560b4(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55B6CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x55BD0; ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_5f56c1875ba63650(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55BD0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x55C34; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____ccda0e2ce549ef5c(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C34U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x55C98; ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C98U)));
    return target(self, p0);
}

// RVA 0x55CD4; ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55CD4; ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55CD4; ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55CD4; ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55D38; ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___flo_4c5fa98b218c6e10(void* self, void* p0, float p1, std::uint32_t p2) {
    using Fn = float (*)(void*, void*, float, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55D38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x55D8C; ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__float___flo_e4e10b1fc1ccf61c(void* self, void* p0, float p1, float p2, float p3) {
    using Fn = float (*)(void*, void*, float, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55D8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55DFC; ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____flo_b89bca17a0b567bc(void* self, void* p0, float p1, float p2, void* p3) {
    using Fn = float (*)(void*, void*, float, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55DFCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55EBC; ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(void* self, void* p0, float p1, void* p2) {
    using Fn = float (*)(void*, void*, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55EBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x55F10; ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int_41d7536632f3ed98(void* self, const void* p0, float p1, const void* p2, std::int32_t p3) {
    using Fn = float (*)(void*, const void*, float, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55F74; ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(void* self, const void* p0, const void* p1) {
    using Fn = float (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F74U)));
    return target(self, p0, p1);
}

// RVA 0x55FC0; ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char________e425da25d0d56082(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55FC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5601C; ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char______s_edf19ba0e09a0090(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5601CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56088; ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__fe27042cc13b82f6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56088U)));
    return target(self, p0, p1, p2);
}

// RVA 0x560E4; ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__7479ef01eb5f9be8(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x560E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x561C0; ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(void* self, void* p0, std::int32_t p1, double p2) {
    using Fn = double (*)(void*, void*, std::int32_t, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x561C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56220; ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56278; ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___d_046962af0be67fda(void* self, void* p0, double p1, std::uint32_t p2) {
    using Fn = double (*)(void*, void*, double, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56278U)));
    return target(self, p0, p1, p2);
}

// RVA 0x562CC; ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__double___fb73f6fb7f1ae65c(void* self, void* p0, double p1, double p2, double p3) {
    using Fn = double (*)(void*, void*, double, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x562CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5633C; ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__int______9fcc8dca534a16d8(void* self, void* p0, double p1, double p2, void* p3) {
    using Fn = double (*)(void*, void*, double, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5633CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x563FC; ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x563FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x56450; ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_____doubl_a77e7fefb7868666(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56450U)));
    return target(self, p0, p1, p2);
}

// RVA 0x564A4; ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_const_____9b12a808b2dfdb04(void* self, const void* p0, double p1, const void* p2, std::int32_t p3) {
    using Fn = double (*)(void*, const void*, double, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x564A4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56508; ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______122d5234119ddeae(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56508U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56564; ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______7ad27090e80649dc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56564U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x565D0; ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___c_282930957f0ec9f4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x565D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5662C; ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_430101b5b91898cc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5662CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56698; ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct__1be2522feea4390c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56698U)));
    return target(self, p0, p1, p2);
}

// RVA 0x569AC; ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569ACU)));
    return target(self, p0, p1);
}

// RVA 0x569AC; ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e829c164f36c64ce(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569ACU)));
    return target(self, p0, p1);
}

// RVA 0x569AC; ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_ffe75bcfcfd8d776(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569ACU)));
    return target(self, p0, p1);
}

// RVA 0x56A00; ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A00U)));
    return target(self, p0);
}

// RVA 0x56A00; ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A00U)));
    return target(self, p0);
}

// RVA 0x56A00; ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char__________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A00U)));
    return target(self, p0);
}

// RVA 0x56AC4; ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int___int__char(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56AC4U)));
    return target(self, p0, p1);
}

// RVA 0x56B04; ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B04U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56B04; ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___5a7d7027314e0dd2(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B04U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56B78; ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____i_9616579bfb853e0e(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B78U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56BD8; ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int__b7e28ca86023fdca(void* self, void* p0, double p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56BD8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x56C50; ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56C50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56CA0; ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iob_39df3e3d2f11be06(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56CA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_loc_797c94594c9bba16(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___2db9bd2f6fd02ce2(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_d26ea6724fd9ab54(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_3a0e5a7daacd50ec(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___0d51df96de3a9298(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___c_b67cc1162fcb8e86(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D00; ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__8cb7bf29fb33e66c(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56D64; ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____c_cd0432efaad5930c(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56D64U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56DB8; ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const____ch_a31af320866d5ac0(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56DB8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x56ED4; ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____stru_6d1e5f834d77a972(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56ED4U)));
    return target(self, p0, p1);
}

// RVA 0x56FE0; ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___6bc4161cc848f2fe(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56FE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57030; ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e7cfa8e3dcce809e(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57030U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57090; ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__7aad2d87d64170a6(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57090U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5717C; ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___3a378c81702e2398(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5717CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x571D0; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___9572a339850d220e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x571D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57234; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___b285e139ab66c25e(void* self, const void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57234U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5729C; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___49d3b2a08f2597ae(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5729CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57300; ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_a4736149b19e94fe(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57300U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57300; ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__9590b9541d5e942a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57300U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x573F0; ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_86fe4f5aa543f39e(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x573F0U)));
    return target(self, p0, p1);
}

// RVA 0x57434; ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_170f283c8bd7ba2e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57434U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57540; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____fc3f0fd81e8a660a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57540U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57590; ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_68bc22eb8caf1942(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57590U)));
    return target(self, p0, p1, p2);
}

// RVA 0x575E0; ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_co_22b2a31d6f5f687e(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x575E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57630; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_02d31f3eebf84762(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57630U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57694; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_ff8b54efa0fe5eb2(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57694U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x576F8; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___01a7f18e42fe643e(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x576F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x577CC; ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const_8379e7c29a42139e(void* self, const void* p0, const void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x577CCU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x578B8; ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void____un_2e636218538cafea(void* self, const void* p0, const void* p1, void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x578B8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x57A08; ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A08U)));
    return target(self, p0, p1);
}

// RVA 0x57A48; ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const____45129d7224599a62(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A48U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57A98; ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int__b2e424dc407c3796(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A98U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57AF8; ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar__fef02d6cd27d02e2(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57AF8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57B58; ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wcha_567a13fad7c5bb96(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B58U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57BA8; ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struc_7ead0999510a5776(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57BA8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57C08; ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_0e1f1e46b5c74ae8(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57C08U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57D14; ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t____0e23c9be3eb1f5fc(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57D14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57DCC; ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57DCCU)));
    return target(self, p0, p1);
}

// RVA 0x57E10; ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____s_ae30a8435f5e43ba(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E10U)));
    return target(self, p0, p1);
}

// RVA 0x57E54; ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int_c0eb35c43ae1c6f6(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E54U)));
    return target(self, p0, p1);
}

// RVA 0x57F60; ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__80ee574d0d14b89a(void* self, const void* p0, const void* p1, std::uint32_t p2) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x57FC4; ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int_c78ed9f397aaf03a(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57FC4U)));
    target(self, p0, p1, p2);
}

// RVA 0x58010; ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58010U)));
    target(self, p0, p1);
}

// RVA 0x58050; ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char_dc3067b8dafa8a04(void* self, void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58050U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x580AC; ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_e0e6146bc9e09e8e(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x580ACU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x58118; ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__bc332f247d4bbf36(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58118U)));
    target(self, p0, p1, p2);
}

// RVA 0x58164; ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__6b4050665c3a1fb4(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58164U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x581C0; ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointe_1a1044c76e9013c4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x581C0U)));
    target(self, p0, p1);
}

// RVA 0x58204; ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58204U)));
    target(self, p0, p1);
}

// RVA 0x58248; ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58248U)));
    target(self, p0, p1);
}

// RVA 0x5828C; ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char______241fb502cd25f418(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5828CU)));
    target(self, p0, p1, p2);
}

// RVA 0x582D8; ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const___ff988c892bb6a3f8(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x582D8U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x58344; ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const___fb3aa1262bea9ba6(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58344U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x583A0; ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char_b03e625530b8b44e(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x583A0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5840C; ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_c_d122afbf8c954344(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5840CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x58468; ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58468U)));
    target(self, p0, p1);
}

// RVA 0x584AC; ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t___452f440341b8e8fc(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x584ACU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x58518; ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void___void(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58518U)));
    target(self, p0);
}

// RVA 0x594AC; ?_sopen@@YAHQEBDHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__sopen(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594ACU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6100C; ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_float(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6100CU)));
    return target(self);
}

// RVA 0x6104C; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6104CU)));
    target(self, p0, p1);
}

// RVA 0x61098; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61098U)));
    target(self, p0, p1);
}

// RVA 0x6F5E8; ?get_flags@__crt_stdio_stream@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t crt_stdio_stream_get_flags(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F5E8U)));
    return target(self);
}

// RVA 0x7065C; ?lowio_handle@__crt_stdio_stream@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t crt_stdio_stream_lowio_handle(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7065CU)));
    return target(self);
}

// RVA 0x7598C; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_0d5357399ffbe2c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7598CU)));
    return target(self);
}

// RVA 0x75A08; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_dee6286b1b5ba92b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A08U)));
    return target(self);
}

// RVA 0x75A84; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ee0355b3fa0e7ece(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A84U)));
    return target(self);
}

// RVA 0x75B00; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__aebbca73d5f1919f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B00U)));
    return target(self);
}

// RVA 0x75B7C; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_cc615a87eb14904f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B7CU)));
    return target(self);
}

// RVA 0x75BF8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_0f1401946dd83bd2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75BF8U)));
    return target(self);
}

// RVA 0x75C74; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__953b99c4f974e981(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75C74U)));
    return target(self);
}

// RVA 0x75CF0; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__5fb40a5414069656(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CF0U)));
    return target(self);
}

// RVA 0x767DC; ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_44b505900051d55e(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x767DCU)));
    return target(self, p0);
}

// RVA 0x76818; ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_69ed003c86d75c5d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76818U)));
    return target(self, p0);
}

// RVA 0x7685C; ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ad3495de94d05eb8(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7685CU)));
    return target(self, p0);
}

// RVA 0x76898; ??$write_floating_point@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a4383e474ccec439(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76898U)));
    return target(self, p0);
}

// RVA 0x768D4; ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_7c3a307f75635ef1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x768D4U)));
    return target(self, p0);
}

// RVA 0x76914; ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_6666bcfb11c30bb0(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76914U)));
    return target(self, p0);
}

// RVA 0x76958; ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__dcd00540c49c3457(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76958U)));
    return target(self, p0);
}

// RVA 0x76998; ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__98e533384986ff9c(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76998U)));
    return target(self, p0);
}

// RVA 0x76CF0; ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76CF0U)));
    return target(self);
}

// RVA 0x76E54; ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E54U)));
    return target(self);
}

// RVA 0x76FF0; ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* scanset_storage_2__data(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76FF0U)));
    return target(self);
}

// RVA 0x7703C; ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7703CU)));
    return target(self);
}

// RVA 0x77074; ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77074U)));
    return target(self);
}

// RVA 0x770B4; ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770B4U)));
    return target(self);
}

// RVA 0x770EC; ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t stream_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770ECU)));
    return target(self);
}

// RVA 0x77114; ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t stream_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77114U)));
    return target(self);
}

// RVA 0x77140; ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t string_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77140U)));
    return target(self);
}

// RVA 0x772A8; ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x772A8U)));
    return target(self);
}

// RVA 0x77370; ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__string_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77370U)));
    return target(self);
}

// RVA 0x77440; ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77440U)));
    return target(self);
}

// RVA 0x774FC; ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_4a69c6ebf55014f9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x774FCU)));
    return target(self);
}

// RVA 0x775FC; ?process_conversion_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_92092cfe3dfacdee(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x775FCU)));
    return target(self);
}

// RVA 0x77700; ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__517300b5c778ca8b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77700U)));
    return target(self);
}

// RVA 0x77800; ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_c5e1ceca471a26d7(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77800U)));
    return target(self, p0, p1);
}

// RVA 0x77890; ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_5ec64b502d24a65e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77890U)));
    return target(self, p0, p1);
}

// RVA 0x77920; ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__5595728d54aa9c59(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77920U)));
    return target(self, p0, p1);
}

// RVA 0x779B0; ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_9aa20d520bc1abd6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x779B0U)));
    return target(self, p0);
}

// RVA 0x77A1C; ?process_literal_character_tchar@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_92daadffedc5038b(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A1CU)));
    return target(self, p0);
}

// RVA 0x77AA0; ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77AA0U)));
    return target(self);
}

// RVA 0x77B34; ?process_state@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77B34U)));
    return target(self);
}

// RVA 0x77BD4; ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD4U)));
    return target(self);
}

// RVA 0x77D7C; ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D7CU)));
    return target(self);
}

// RVA 0x77DD4; ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DD4U)));
    return target(self);
}

// RVA 0x77E40; ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__a0b93d0fd2e81e11(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E40U)));
    return target(self);
}

// RVA 0x77E94; ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E94U)));
    return target(self);
}

// RVA 0x77FE0; ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FE0U)));
    return target(self);
}

// RVA 0x78098; ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78098U)));
    return target(self);
}

// RVA 0x78314; ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78314U)));
    target(self);
}

// RVA 0x78450; ?scan_optional_literal_character_trail_bytes_tchar@?$format_string_parser@D@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_literal_character_trail_bytes_tchar(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78450U)));
    return target(self, p0);
}

// RVA 0x784B4; ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784B4U)));
    return target(self);
}

// RVA 0x7866C; ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7866CU)));
    return target(self);
}

// RVA 0x78894; ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78894U)));
    target(self);
}

// RVA 0x788BC; ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool scanset_buffer_wchar_t__test(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788BCU)));
    return target(self, p0);
}

// RVA 0x78918; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78918U)));
    target(self, p0);
}

// RVA 0x78954; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78954U)));
    target(self, p0);
}

// RVA 0x78994; ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78994U)));
    target(self, p0);
}

// RVA 0x789D0; ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void stream_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789D0U)));
    target(self, p0);
}

// RVA 0x789F4; ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void stream_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789F4U)));
    target(self, p0);
}

// RVA 0x78A20; ?validate@?$format_string_parser@D@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_w_af30ec3d1c206b1c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78A4C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A4CU)));
    return target(self);
}

// RVA 0x78EEC; ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t__b54a558afefc5ec5(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EECU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x78EEC; ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t__ccf9304c580d7fc1(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EECU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x795C8; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_230a4eff9ed83e97(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x795C8U)));
    return target(self, p0);
}

// RVA 0x795C8; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ce8d009fb719e80a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x795C8U)));
    return target(self, p0);
}

// RVA 0x795C8; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_66b940953b39c26f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x795C8U)));
    return target(self, p0);
}

// RVA 0x79654; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_be04aa4af4aacb7f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79654U)));
    return target(self, p0);
}

// RVA 0x79654; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_2d296d35855ab204(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79654U)));
    return target(self, p0);
}

// RVA 0x79654; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_bdeae13bfae2411f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79654U)));
    return target(self, p0);
}

// RVA 0x796E4; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a6d82d33d76f2ec8(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796E4U)));
    return target(self, p0);
}

// RVA 0x796E4; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_262babab585e2491(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796E4U)));
    return target(self, p0);
}

// RVA 0x796E4; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_d76d169883a6b090(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796E4U)));
    return target(self, p0);
}

// RVA 0x79770; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_9c0e9ec03dec0180(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79770U)));
    return target(self, p0);
}

// RVA 0x79770; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_9a124e5891f6e65f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79770U)));
    return target(self, p0);
}

// RVA 0x79770; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_1b75783930361320(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79770U)));
    return target(self, p0);
}

// RVA 0x797FC; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a092e6f88e125fee(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x797FCU)));
    return target(self, p0);
}

// RVA 0x797FC; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_a68331a2dc72071b(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x797FCU)));
    return target(self, p0);
}

// RVA 0x797FC; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_0498900f28fea0c6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x797FCU)));
    return target(self, p0);
}

// RVA 0x79888; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_8caefd66e840c1d6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79888U)));
    return target(self, p0);
}

// RVA 0x79888; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_555b0bac0ea3a399(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79888U)));
    return target(self, p0);
}

// RVA 0x79888; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_635429c65ebca2b6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79888U)));
    return target(self, p0);
}

// RVA 0x79918; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_156b219ad8a5fdf2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79918U)));
    return target(self, p0);
}

// RVA 0x79918; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e3cd0605180e1dbf(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79918U)));
    return target(self, p0);
}

// RVA 0x79918; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_f6874ad48b91c8ca(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79918U)));
    return target(self, p0);
}

// RVA 0x799A0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_099d5e0eadda5dd6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x799A0U)));
    return target(self, p0);
}

// RVA 0x799A0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f8daed50695b8c21(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x799A0U)));
    return target(self, p0);
}

// RVA 0x799A0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_c736f1d3ab1c601e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x799A0U)));
    return target(self, p0);
}

// RVA 0x79A2C; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_48200b89fb9b326e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A2CU)));
    return target(self, p0);
}

// RVA 0x79A2C; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_f3047e0329c6330f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A2CU)));
    return target(self, p0);
}

// RVA 0x79A2C; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_6706265de3cc1e0e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A2CU)));
    return target(self, p0);
}

// RVA 0x79AB8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_f382ea7a7092306f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79AB8U)));
    return target(self, p0);
}

// RVA 0x79AB8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_d58e3204e18a014a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79AB8U)));
    return target(self, p0);
}

// RVA 0x79AB8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_ecc407ff8eda8da7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79AB8U)));
    return target(self, p0);
}

// RVA 0x79B44; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_3c7d5f8d2c40b3f7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79B44U)));
    return target(self, p0);
}

// RVA 0x79B44; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_6a011c5839b461a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79B44U)));
    return target(self, p0);
}

// RVA 0x79B44; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_af231a0e7e945157(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79B44U)));
    return target(self, p0);
}

// RVA 0x79BD0; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_7e59f2ac493ceff7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79BD0U)));
    return target(self, p0);
}

// RVA 0x79BD0; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_dec5a5fca2b53b48(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79BD0U)));
    return target(self, p0);
}

// RVA 0x79BD0; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_490604fce1f3d59f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79BD0U)));
    return target(self, p0);
}

// RVA 0x79C5C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_953fcb4f2f453eef(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79C5CU)));
    return target(self, p0);
}

// RVA 0x79C5C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_b6c3a175e1b8b5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79C5CU)));
    return target(self, p0);
}

// RVA 0x79C5C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_4e19bc6c8f6fdd8f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79C5CU)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_96238683f8f8888c(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_72ef08d11b29db2d(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_1862f827c1f4a0d4(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1974409e351671eb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_2420c3ab85e7d2f0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E00; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_78a28e7532c55523(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E00U)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f49a410a6759f924(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c8e2f4cb2d0ce2bb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_9181f072c7739744(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_4db5fe0effdfdd73(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_1b0d7b371b0ea572(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79E8C; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_ef18c346eae81993(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E8CU)));
    return target(self, p0);
}

// RVA 0x79F18; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_42086a3ec4f992a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F18U)));
    return target(self, p0);
}

// RVA 0x79F18; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_230a7f9691bd1f05(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F18U)));
    return target(self, p0);
}

// RVA 0x79F18; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e6168103d53bd488(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F18U)));
    return target(self, p0);
}

// RVA 0x79FA4; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_b226aba0a2ecacd9(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FA4U)));
    return target(p0);
}

// RVA 0x79FA4; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f90fac910afa29f8(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FA4U)));
    return target(p0);
}

// RVA 0x79FA4; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_035dbbb71c255a81(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FA4U)));
    return target(p0);
}

// RVA 0x79FD4; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f05e955141912945(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FD4U)));
    return target(p0);
}

// RVA 0x79FD4; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c6b2c9e461534e1c(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FD4U)));
    return target(p0);
}

// RVA 0x79FD4; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_b5b20eac7cb59125(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FD4U)));
    return target(p0);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____44e25264321f4bb7(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____deb5d1fbaa9299aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____266ab3ed031a4c47(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_70a05685218380a1(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e52d0ea74eab2f78(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A004; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_3d072438596afc0a(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A004U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_4ce8ac8f45b019c3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c694d7eebe2f69aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_eaf50c3921f483f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_07bd499e07836709(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_b2d166e565c497f0(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_044d8e90a64080f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A090; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_c20eeede4a6f6eea(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A090U)));
    target(self, p0, p1, p2);
}

// RVA 0x7A270; ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_aa3272cfebf01797(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A270U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x7A2E4; ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_6644d16f04d889d2(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A2E4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x7AA10; ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_force_decimal_point(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AA10U)));
    target(self, p0, p1);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____356d7c20675ee691(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b4fee95e8021acd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____6abc83e0ac8471a1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_51ba1fe712cd59b3(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_b9f44426ba8945e2(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_76b8c3dd8d755629(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_a5c6aef4257ee074(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7ACC4; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_6378f0bd0aea55f7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ca3ad9ae01c9db9d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5e8a050a67257cd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_997ee3c54cae200d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6c26224d15aea43b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_902c673f266d6a1a(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_820a8690eb998d0d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AD7C; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bf6310fe2b472f14(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD7CU)));
    return target(self, p0);
}

// RVA 0x7AE34; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0469bfa4e74b0728(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AE34U)));
    return target(self);
}

// RVA 0x7B054; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e8faf06e2ea0bb57(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B054U)));
    return target(self);
}

// RVA 0x7B324; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8fdb0249e8bde71d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B324U)));
    return target(self);
}

// RVA 0x7B5EC; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_e8a997d8c01190f0(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B5ECU)));
    return target(self);
}

// RVA 0x7B848; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_484f285a1812d30f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B848U)));
    return target(self);
}

// RVA 0x7BB60; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_087c288729990ea6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB60U)));
    return target(self);
}

// RVA 0x7BDC0; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_cecfb9e8a9de94bd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BDC0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1394901b36fc81a9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_c12517ae406a0272(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_cb6c5e9e3ec54b61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_5522fcd14a017371(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f8a6d2662a34438(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0D0; ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7cdff3f93ddeee91(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(self);
}

// RVA 0x7C0F0; ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_24c850d55dab26f7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0F0U)));
    return target(self);
}

// RVA 0x7C0F0; ?state_case_normal_common@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_c1b82189cb22063a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0F0U)));
    return target(self);
}

// RVA 0x7C19C; ?state_case_normal_common@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f54a676ba97d945c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C19CU)));
    return target(self);
}

// RVA 0x7C23C; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3621fc2dce9e476f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C23CU)));
    return target(self);
}

// RVA 0x7C3B4; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1c1be6f95b6f82f8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C3B4U)));
    return target(self);
}

// RVA 0x7C52C; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34c9550853b7eed1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C52CU)));
    return target(self);
}

// RVA 0x7C6A4; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b488612a3c726c5e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6A4U)));
    return target(self);
}

// RVA 0x7C81C; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a5b0ec59ede02e27(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C81CU)));
    return target(self);
}

// RVA 0x7C81C; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_3b70d640e193094d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C81CU)));
    return target(self);
}

// RVA 0x7C9B8; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_bbb55ef774926500(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9B8U)));
    return target(self);
}

// RVA 0x7CB54; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e539c9cd94e8787e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB54U)));
    return target(self);
}

// RVA 0x7CCF0; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaaaa01129b943ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCF0U)));
    return target(self);
}

// RVA 0x7CF38; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d4219b11b60f4721(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF38U)));
    return target(self);
}

// RVA 0x7D194; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b55a752362834e1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D194U)));
    return target(self);
}

// RVA 0x7D3CC; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_008470422e440596(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3CCU)));
    return target(self);
}

// RVA 0x7D3CC; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_4bb90a05a337c5fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3CCU)));
    return target(self);
}

// RVA 0x7D674; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_76eaf30fd1e78c59(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D674U)));
    return target(self);
}

// RVA 0x7D934; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e971ddc6bddc833f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D934U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758224a084566f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda79969f17ae53f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811858532d83365(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed41dfee9e7417(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561ef9e53d890c61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DBD8; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c1d1f36aa01b1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBD8U)));
    return target(self);
}

// RVA 0x7DC44; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4799b8eb52bc660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DC44U)));
    return target(self);
}

// RVA 0x7DC44; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf478150a2bf3a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DC44U)));
    return target(self);
}

// RVA 0x7DC44; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50100f13ff7f3f40(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DC44U)));
    return target(self);
}

// RVA 0x7DD40; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9b6ccd8f2b5f3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD40U)));
    return target(self);
}

// RVA 0x7DD40; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af070a046cff07a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD40U)));
    return target(self);
}

// RVA 0x7DD40; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_822689b7775a163d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD40U)));
    return target(self);
}

// RVA 0x7DD40; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795702922fda6a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD40U)));
    return target(self);
}

// RVA 0x7DD40; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ec51430355aa1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD40U)));
    return target(self);
}

// RVA 0x7DDB0; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7834bb54b660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDB0U)));
    return target(self);
}

// RVA 0x7DDB0; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dc6598fb39562(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDB0U)));
    return target(self);
}

// RVA 0x7DDB0; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e9038ad0cba0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDB0U)));
    return target(self);
}

// RVA 0x7DEB4; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50759b24a08480ea(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEB4U)));
    return target(self);
}

// RVA 0x7DEB4; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7d269f17b461a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEB4U)));
    return target(self);
}

// RVA 0x7DEB4; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ba8532d88d74(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEB4U)));
    return target(self);
}

// RVA 0x7DEB4; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6adfee9eb9c2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEB4U)));
    return target(self);
}

// RVA 0x7E044; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479968eb52bbde1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E044U)));
    return target(self);
}

// RVA 0x7E044; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf4e8150a2cb1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E044U)));
    return target(self);
}

// RVA 0x7E044; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104a13ff7fa381(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E044U)));
    return target(self);
}

// RVA 0x7E24C; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9efccd8f316ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E24CU)));
    return target(self);
}

// RVA 0x7E24C; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0723046cff321e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E24CU)));
    return target(self);
}

// RVA 0x7E24C; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226aeb7775a551c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E24CU)));
    return target(self);
}

// RVA 0x7E24C; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795892922fdd11e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E24CU)));
    return target(self);
}

// RVA 0x7E400; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7334bb54ade1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E400U)));
    return target(self);
}

// RVA 0x7E400; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613ddd598fb3bc77(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E400U)));
    return target(self);
}

// RVA 0x7E400; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e4038ad0c321(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E400U)));
    return target(self);
}

// RVA 0x7E630; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____ba235cb8dd897f17(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E630U)));
    return target(self, p0);
}

// RVA 0x7E630; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____017663cca6c800a7(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E630U)));
    return target(self, p0);
}

// RVA 0x7E630; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1dabd672df0baba9(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E630U)));
    return target(self, p0);
}

// RVA 0x7E630; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_92a8f9ce5a3500cf(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E630U)));
    return target(self, p0);
}

// RVA 0x7E6E0; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____540f3af222e811b4(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6E0U)));
    return target(self, p0);
}

// RVA 0x7E6E0; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ff5e31924b3cc582(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6E0U)));
    return target(self, p0);
}

// RVA 0x7E6E0; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_79b7a6c3bdf76994(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6E0U)));
    return target(self, p0);
}

// RVA 0x7E7CC; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_86d3fe749cc43a3b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E7CCU)));
    return target(self, p0);
}

// RVA 0x7E7CC; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_73a00703987b71ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E7CCU)));
    return target(self, p0);
}

// RVA 0x7E7CC; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_2b006d78952468d1(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E7CCU)));
    return target(self, p0);
}

// RVA 0x7E7CC; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f3845d9bc26d8ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E7CCU)));
    return target(self, p0);
}

// RVA 0x7E878; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fcc957671ba581b4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E878U)));
    return target(self, p0);
}

// RVA 0x7E878; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_beae0122c3c9833a(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E878U)));
    return target(self, p0);
}

// RVA 0x7E878; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_96e343f933b56ff4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E878U)));
    return target(self, p0);
}

// RVA 0x7E9C8; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d479837024f28f1f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E9C8U)));
    return target(self, p0, p1);
}

// RVA 0x7E9C8; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d78c59349f8b4c4f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E9C8U)));
    return target(self, p0, p1);
}

// RVA 0x7E9C8; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34f6ca4f9770fa8d(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E9C8U)));
    return target(self, p0, p1);
}

// RVA 0x7EB54; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5f94267767b108c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EB54U)));
    return target(self, p0, p1);
}

// RVA 0x7EB54; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_a07e66cecd80032e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EB54U)));
    return target(self, p0, p1);
}

// RVA 0x7EB54; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_63e5db008b24bc64(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EB54U)));
    return target(self, p0, p1);
}

// RVA 0x7ECE8; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_03e57f3dba35847b(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECE8U)));
    return target(self, p0, p1);
}

// RVA 0x7ECE8; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d896ca37dcd737cb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECE8U)));
    return target(self, p0, p1);
}

// RVA 0x7ECE8; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8ab5bf5743574795(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECE8U)));
    return target(self, p0, p1);
}

// RVA 0x7ECE8; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_d42f090e00829ecb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECE8U)));
    return target(self, p0, p1);
}

// RVA 0x7EE78; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_084e42ec606e78c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE78U)));
    return target(self, p0, p1);
}

// RVA 0x7EE78; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9168754225c0ec06(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE78U)));
    return target(self, p0, p1);
}

// RVA 0x7EE78; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_a27d624d15a86304(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE78U)));
    return target(self, p0, p1);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758e24a0846ad3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c569f17b3003(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811b18532d87e29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6ddfee9ebedb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f0de53d892e5d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c511f36aa5a0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9eaccd8f30e4f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af071e046cff299f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226b5b7775a6101(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795842922fdc89f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ed91430357c9d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F010; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69081c93520e1ecd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F010U)));
    return target(self);
}

// RVA 0x7F0A0; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4798f8eb52bb1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F0A0U)));
    return target(self);
}

// RVA 0x7F0A0; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf538150a2d39e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F0A0U)));
    return target(self);
}

// RVA 0x7F0A0; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104313ff7f979c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F0A0U)));
    return target(self);
}

// RVA 0x7F1A8; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6c34bb54a1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1A8U)));
    return target(self);
}

// RVA 0x7F1A8; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dd2598fb3a9c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1A8U)));
    return target(self);
}

// RVA 0x7F1A8; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972dd038ad0b73c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1A8U)));
    return target(self);
}

// RVA 0x7F2B0; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5075a924a08498b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F2B0U)));
    return target(self);
}

// RVA 0x7F2B0; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c069f17b2784(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F2B0U)));
    return target(self);
}

// RVA 0x7F2B0; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ac8532d875aa(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F2B0U)));
    return target(self);
}

// RVA 0x7F2B0; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed58dfee9e9b2c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F2B0U)));
    return target(self);
}

// RVA 0x7F338; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479848eb52b9f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F338U)));
    return target(self);
}

// RVA 0x7F338; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf608150a2e9b5(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F338U)));
    return target(self);
}

// RVA 0x7F338; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50103813ff7f84eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F338U)));
    return target(self);
}

// RVA 0x7F450; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9ddccd8f2f838(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F450; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0731046cff49e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F450; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226a0b7775a3d52(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F450; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795972922fde8e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F510; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6134bb548f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F510U)));
    return target(self);
}

// RVA 0x7F510; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613def598fb3db0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F510U)));
    return target(self);
}

// RVA 0x7F510; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972d2038ad0a48b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F510U)));
    return target(self);
}

// RVA 0x7F660; ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_bcfb282c6235b65b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F660U)));
    return target(self);
}

// RVA 0x7F660; ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ec2e8445ccba0666(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F660U)));
    return target(self);
}

// RVA 0x7F660; ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_2cd75e605d047e83(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F660U)));
    return target(self);
}

// RVA 0x7F750; ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_6801cc8718816833(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F750U)));
    return target(self);
}

// RVA 0x7F750; ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_e1bc3df490befa98(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F750U)));
    return target(self);
}

// RVA 0x7F750; ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_c58c939d26027493(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F750U)));
    return target(self);
}

// RVA 0x7F844; ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_8f38b50a5019b1a4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F844U)));
    return target(self);
}

// RVA 0x7F844; ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_5dbb9425052b7481(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F844U)));
    return target(self);
}

// RVA 0x7F844; ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_296b388611bb23fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F844U)));
    return target(self);
}

// RVA 0x7F934; ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_afde21e3b1b8faec(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F934U)));
    return target(self);
}

// RVA 0x7F934; ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_eec4c45072d8a103(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F934U)));
    return target(self);
}

// RVA 0x7F934; ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_2d3a57b00318140c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F934U)));
    return target(self);
}

// RVA 0x7FA28; ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA28U)));
    return target(self);
}

// RVA 0x7FAE4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_dbd260ac6bb0ac2e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FAE4U)));
    return target(self);
}

// RVA 0x7FAE4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_0879a33741b1df37(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FAE4U)));
    return target(self);
}

// RVA 0x7FAE4; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_8c56e1644580b356(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FAE4U)));
    return target(self);
}

// RVA 0x7FC28; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_68b8e4371a2109e6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC28U)));
    return target(self);
}

// RVA 0x7FC28; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_04c71a8b8e7f89d1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC28U)));
    return target(self);
}

// RVA 0x7FC28; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_35440de4eee23dc6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC28U)));
    return target(self);
}

// RVA 0x7FD74; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__console_output_adapter_c_b8c05d0482f8c067(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD74U)));
    return target(self);
}

// RVA 0x7FD74; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__stream_output_adapter_ch_fd8a67bc1981f6be(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD74U)));
    return target(self);
}

// RVA 0x7FD74; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__string_output_adapter_ch_f4af5df737e8c9a1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD74U)));
    return target(self);
}

// RVA 0x7FD74; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapte_289ac7759a24b943(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD74U)));
    return target(self);
}

// RVA 0x7FD74; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_a282b7a158d01f8c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD74U)));
    return target(self);
}

// RVA 0x7FDA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_87ecb48e9df0acc0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA8U)));
    return target(self);
}

// RVA 0x7FDA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_83dd33206d23cfe7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA8U)));
    return target(self);
}

// RVA 0x7FDA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_b41abfe5431d03e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA8U)));
    return target(self);
}

// RVA 0x7FDA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_62d89df525504e58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA8U)));
    return target(self);
}

// RVA 0x7FDA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f21bccf853e3fc9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA8U)));
    return target(self);
}

// RVA 0x7FE50; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_d73fa147ffabfab8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FE50U)));
    return target(self);
}

// RVA 0x7FEF8; ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__write_character_without_count_update(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FEF8U)));
    return target(self, p0);
}

// RVA 0x7FF40; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_8454d4a30fda64c3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FF40U)));
    return target(self, p0);
}

// RVA 0x7FF40; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_267a24ebdccc393c(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FF40U)));
    return target(self, p0);
}

// RVA 0x80070; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fc593eb1f32a91a6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80070U)));
    return target(self, p0);
}

// RVA 0x80140; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9c7d5acae025d07b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80140U)));
    return target(self, p0);
}

// RVA 0x80140; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_976588a456511764(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80140U)));
    return target(self, p0);
}

// RVA 0x80140; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a6660ca5d858092d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80140U)));
    return target(self, p0);
}

// RVA 0x80224; ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e3d8c3e067240e86(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80224U)));
    return target(self, p0);
}

// RVA 0x802D4; ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void string_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x802D4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x80380; ?write_string_impl@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter__0c22aa37abeef842(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80380U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x81AE0; ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81AE0U)));
    return target(p0);
}

// RVA 0x81B30; ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81B30U)));
    return target(p0);
}

// RVA 0x93A54; ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_cf513b492f3b79b0(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93A54U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x93AB8; ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_12ded2bbe57e6eb4(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93AB8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x93B20; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____4ca5b571d3724d0a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93B20U)));
    return target(self);
}

// RVA 0x93D2C; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____d87e9ec2f8e34f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93D2CU)));
    return target(self);
}

// RVA 0x93FE8; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____47c667fb8f67d73a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93FE8U)));
    return target(self);
}

// RVA 0x941F4; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_aa4bf4697381ec96(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x941F4U)));
    return target(self);
}

// RVA 0x9442C; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_2381f711fcb53f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9442CU)));
    return target(self);
}

// RVA 0x94718; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_278258662738dfa6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94718U)));
    return target(self);
}

// RVA 0x94954; ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____09a2f0f2904a9bcd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94954U)));
    return target(self);
}

// RVA 0x94954; ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____e3bb27434e41fffc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94954U)));
    return target(self);
}

// RVA 0x94954; ?state_case_normal_common@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____c8b15b9a72a7d79d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94954U)));
    return target(self);
}

// RVA 0x949F0; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____199455159b850b29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949F0U)));
    return target(self);
}

// RVA 0x949F0; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____455da1cc8290b7d9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949F0U)));
    return target(self);
}

// RVA 0x94B68; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____1eb6217245f1593e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B68U)));
    return target(self);
}

// RVA 0x94CE0; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c6771d6e76e96a3d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94CE0U)));
    return target(self);
}

// RVA 0x94CE0; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ac3fd6ade496fa4d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94CE0U)));
    return target(self);
}

// RVA 0x94E7C; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd878f1b8361493e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94E7CU)));
    return target(self);
}

// RVA 0x95018; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a8990920bcaa99d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95018U)));
    return target(self);
}

// RVA 0x95018; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____40ef75d3596ef4e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95018U)));
    return target(self);
}

// RVA 0x9521C; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____22ed356b6ee3b0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9521CU)));
    return target(self);
}

// RVA 0x95438; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c41d31329db9f68c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95438U)));
    return target(self);
}

// RVA 0x95438; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_bc880a72a63bb6fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95438U)));
    return target(self);
}

// RVA 0x956BC; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_01bea314ac53a0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x956BCU)));
    return target(self);
}

// RVA 0x95958; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____e4dce0a1d5f60991(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95958U)));
    return target(self, p0);
}

// RVA 0x95958; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b666ee5536a68346(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95958U)));
    return target(self, p0);
}

// RVA 0x95958; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____130626ce21426e41(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95958U)));
    return target(self, p0);
}

// RVA 0x95A2C; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d2ae5e5c219a351d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95A2CU)));
    return target(self, p0);
}

// RVA 0x95A2C; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c642f88b9971f346(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95A2CU)));
    return target(self, p0);
}

// RVA 0x95A2C; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_1a346eb08a79c22d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95A2CU)));
    return target(self, p0);
}

// RVA 0x95AEC; ?write_string_impl@?$output_adapter_common@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void output_adapter_common_char__class___crt_stdio_output__console_output_adapter_ch_9aa588207909dee9(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95AECU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x95B94; ?write_string_impl@?$output_adapter_common@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_9a12116cd98e53ad(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95B94U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x982C0; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_4faf0a58a93e43b3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x982C0U)));
    return target(self);
}

// RVA 0x9833C; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_521a1c40b53dc3ef(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9833CU)));
    return target(self);
}

// RVA 0x983B8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_d6823719e55b1e8a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x983B8U)));
    return target(self);
}

// RVA 0x98434; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_eef8586645fac646(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98434U)));
    return target(self);
}

// RVA 0x98AA4; ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_a05fd78f6d18b345(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98AA4U)));
    return target(self, p0);
}

// RVA 0x98AE0; ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_31550cb32f5059e9(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98AE0U)));
    return target(self, p0);
}

// RVA 0x98B1C; ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_986fcdb6edb28b08(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98B1CU)));
    return target(self, p0);
}

// RVA 0x98B5C; ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_b4481d0b2ba738ac(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98B5CU)));
    return target(self, p0);
}

// RVA 0x98C30; ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t console_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98C30U)));
    return target(self);
}

// RVA 0x98C58; ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98C58U)));
    return target(self);
}

// RVA 0x98C98; ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98C98U)));
    return target(self);
}

// RVA 0x98D7C; ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__console_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D7CU)));
    return target(self);
}

// RVA 0x98E14; ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98E14U)));
    return target(self);
}

// RVA 0x98EB8; ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_70221c1e317048a6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98EB8U)));
    return target(self);
}

// RVA 0x98FB8; ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_7b15f58341b400ca(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98FB8U)));
    return target(self);
}

// RVA 0x990B8; ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_7bf048b91fcdd0b6(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x990B8U)));
    return target(self, p0, p1);
}

// RVA 0x99148; ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_82dc3bb5fc3a49ea(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99148U)));
    return target(self, p0, p1);
}

// RVA 0x991D8; ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_293ef41271d9c3a3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x991D8U)));
    return target(self, p0);
}

// RVA 0x99244; ?process_state@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99244U)));
    return target(self);
}

// RVA 0x992DC; ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x992DCU)));
    return target(self);
}

// RVA 0x99428; ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99428U)));
    return target(self);
}

// RVA 0x99488; ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_9d04d71da3d537d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99488U)));
    return target(self);
}

// RVA 0x994EC; ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994ECU)));
    target(self, p0);
}

// RVA 0x99530; ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99530U)));
    target(self, p0);
}

// RVA 0x9D36C; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D36CU)));
    return target(p0, p1);
}

// RVA 0x9D4E8; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_p_be77f5a12256812e(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D4E8U)));
    return target(p0, p1);
}

// RVA 0x9D764; ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D764U)));
    return target(self);
}

// RVA 0xA3B58; ?__crt_time_is_day_valid@@YA_NHHH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_day_valid(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = bool (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3B58U)));
    return target(p0, p1, p2);
}

// RVA 0xA4D4C; ??$__crt_time_is_leap_year@J@@YA_NJ@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_long(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4D4CU)));
    return target(p0);
}

// RVA 0xA6CE8; ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_char__set_variable_in_environment_nolock_char____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6CE8U)));
    return target(p0, p1);
}

// RVA 0xA6CF8; ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_wchar_t__set_variable_in_environment_nolock_wchar_t____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6CF8U)));
    return target(p0, p1);
}

// RVA 0xB0C4C; ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffe_2bda7495da2fa8fc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0C4CU)));
    return target(p0);
}

} // namespace windissect_calls
