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
if (live_timestamp != 1776014289U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "fe27ab8b89e557db42de473ee6e9855fdde035dfde98944bb255d123bff4e0e3"; }

// RVA 0x1028; ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1028U)));
    return target(self, p0, p1);
}

// RVA 0x11E8; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__aebbca73d5f1919f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11E8U)));
    return target(self);
}

// RVA 0x1FD4; ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD4U)));
    return target(self);
}

// RVA 0x2014; ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2014U)));
    target(self, p0);
}

// RVA 0x20B4; ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_____doubl_a77e7fefb7868666(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2118; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2041ce06a1e8f3a7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2118U)));
    return target(self, p0);
}

// RVA 0x2118; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_084d71fdbdbca8b7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2118U)));
    return target(self, p0);
}

// RVA 0x21E4; ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct__1be2522feea4390c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x24CC; ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_578b1e2eb88b0b3e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x28A8; ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(void* self, void* p0, float p1, float p2) {
    using Fn = float (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x28A8; ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(void* self, void* p0, double p1, double p2) {
    using Fn = double (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x29D8; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_3a0e5a7daacd50ec(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x32F0; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____a7a4ec5ef384d94a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4A14; ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___u_e4af1f1e61792688(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A14U)));
    return target(self, p0);
}

// RVA 0x4C84; ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____do_878fa319528089d2(void* self, void* p0, double p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C84U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x57CC; ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57CCU)));
    return target(self);
}

// RVA 0x580C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x580CU)));
    return target(self);
}

// RVA 0x580C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x580CU)));
    return target(self);
}

// RVA 0x5834; ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5834U)));
    target(self, p0);
}

// RVA 0x5880; ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t string_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5880U)));
    return target(self);
}

// RVA 0x58A4; ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void string_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58A4U)));
    target(self, p0);
}

// RVA 0x5994; ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_5ec64b502d24a65e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5994U)));
    return target(self, p0, p1);
}

// RVA 0x5A18; ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A18U)));
    return target(self);
}

// RVA 0x5A74; ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_747314875fdd4f58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A74U)));
    return target(self);
}

// RVA 0x5AD8; ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__string_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AD8U)));
    return target(self);
}

// RVA 0x5BF0; ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF0U)));
    return target(self);
}

// RVA 0x5C7C; ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C7CU)));
    return target(self);
}

// RVA 0x5D14; ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D14U)));
    return target(self);
}

// RVA 0x78D0; ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__bc5c249dbebd1ef6(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7BFC; ??$?RV<lambda_9bd929c17696992ce54f1d748594fc62>@@AEAV<lambda_082c17da81b0962e08c0587ee0fac50c>@@V<lambda_9c08ac857f4975304d44e9f601d9b878>@@@?$__crt_seh_guarded_call@PEAD@@QEAAPEAD$$QEAV<lambda_9bd929c17696992ce54f1d748594fc62>@@AEAV<lambda_082c17da81b0962e08c0587ee0fac50c>@@$$QEAV<lambda_9c08ac857f4975304d44e9f601d9b878>@@@Z; PDB internal.
[[nodiscard]] inline void* crt_seh_guarded_call_char____operator___class__lambda_9bd929c17696992ce54f1d748_46e59d636c44b963(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BFCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DEC; ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DECU)));
    return target(self, p0);
}

// RVA 0x8788; ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t string_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8788U)));
    return target(self);
}

// RVA 0x87B0; ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void string_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87B0U)));
    target(self, p0);
}

// RVA 0x87F4; ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void___int(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87F4U)));
    return target(self, p0);
}

// RVA 0x8904; ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8904U)));
    return target(self, p0);
}

// RVA 0x89A4; ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89A4U)));
    return target(self, p0);
}

// RVA 0x91A0; ?is_os_call@__crt_state_management@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool crt_state_management_is_os_call(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91A0U)));
    return target(self);
}

// RVA 0x9D10; ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__c360ea376260b4c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D10U)));
    return target(self);
}

// RVA 0x9FBC; ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a01fda862adde63a(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FBCU)));
    return target(self, p0, p1);
}

// RVA 0xA040; ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__0d3ab4738a1ae7da(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA040U)));
    return target(self);
}

// RVA 0xA210; ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA210U)));
    return target(self);
}

// RVA 0xA884; ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA884U)));
    target(self);
}

// RVA 0xA8B0; ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA8B0U)));
    target(self);
}

// RVA 0xA960; ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA960U)));
    return target(self);
}

// RVA 0xB578; ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___936dc5abd550f416(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB578U)));
    return target(self, p0, p1);
}

// RVA 0xB614; ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB614U)));
    return target(self, p0, p1);
}

// RVA 0xC480; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2427433293520d81(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC480U)));
    return target(self, p0, p1);
}

// RVA 0xC6BC; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4eca1430356320(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC6BCU)));
    return target(self);
}

// RVA 0xC6BC; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69080d93520e0550(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC6BCU)));
    return target(self);
}

// RVA 0xC830; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_887f0d3b6abd03eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC830U)));
    return target(self);
}

// RVA 0xC940; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_44dd916572927cf2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC940U)));
    return target(self);
}

// RVA 0xCFE8; ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCFE8U)));
    return target(self, p0, p1);
}

// RVA 0xD070; ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float___float__float(void* self, void* p0, float p1) {
    using Fn = float (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD070U)));
    return target(self, p0, p1);
}

// RVA 0xD070; ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double___double__double(void* self, void* p0, double p1) {
    using Fn = double (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD070U)));
    return target(self, p0, p1);
}

// RVA 0xD0D0; ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int___int__int(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD0D0U)));
    return target(self, p0, p1);
}

// RVA 0xD1D0; ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_87efda999b6f9dc0(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD330; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____i_0ce1decb4ca41c3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD330U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD420; ??$?RV<lambda_7777bce6b2f8c936911f934f8298dc43>@@AEAV<lambda_f03950bc5685219e0bcd2087efbe011e>@@V<lambda_3883c3dff614d5e0c5f61bb1ac94921c>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_7777bce6b2f8c936911f934f8298dc43>@@AEAV<lambda_f03950bc5685219e0bcd2087efbe011e>@@$$QEAV<lambda_3883c3dff614d5e0c5f61bb1ac94921c>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_7777bce6b2f8c936911f934f8298_0d89576904b3d346(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD420U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD488; ??$?RV<lambda_c376a267cfb53b6959b3b692ec76b120>@@AEAV<lambda_9a32fed5bf61b6b509b2d3f6003082a1>@@V<lambda_572fbb9fa0ab338edf41edfd4b5fcc8d>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_c376a267cfb53b6959b3b692ec76b120>@@AEAV<lambda_9a32fed5bf61b6b509b2d3f6003082a1>@@$$QEAV<lambda_572fbb9fa0ab338edf41edfd4b5fcc8d>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_c376a267cfb53b6959b3b692ec76_4641ee66dedb2804(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD488U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD4E0; ??$?RV<lambda_638799b9deba96c50f710eeac98168cd>@@AEAV<lambda_22ebabd17bc4fa466a2aca6d8deb888d>@@V<lambda_a6f7d7db0129f75315ebf26d50c089f1>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_638799b9deba96c50f710eeac98168cd>@@AEAV<lambda_22ebabd17bc4fa466a2aca6d8deb888d>@@$$QEAV<lambda_a6f7d7db0129f75315ebf26d50c089f1>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_638799b9deba96c50f710eeac981_e5f3e8b872043e77(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD4E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD548; ??$?RV<lambda_751a882b2c74d4b022dec766aa51a29a>@@AEAV<lambda_628dfdc04ba53c8bfc02c9951375f3f5>@@V<lambda_f6c7be5f7998530c34de24c7437d6b54>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_751a882b2c74d4b022dec766aa51a29a>@@AEAV<lambda_628dfdc04ba53c8bfc02c9951375f3f5>@@$$QEAV<lambda_f6c7be5f7998530c34de24c7437d6b54>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_751a882b2c74d4b022dec766aa51_324d4ac2a94def59(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD548U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD5F4; ??$?RV<lambda_638071c8ff4a7adc38ebf97819af8252>@@AEAV<lambda_c24b6d9e7c4576f9a5efdbd124f9441f>@@V<lambda_b22ff52eb36be97581a67924712ed724>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_638071c8ff4a7adc38ebf97819af8252>@@AEAV<lambda_c24b6d9e7c4576f9a5efdbd124f9441f>@@$$QEAV<lambda_b22ff52eb36be97581a67924712ed724>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_638071c8ff4a7adc38ebf97819af_40e02a086e985435(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD5F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD830; ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long_b1f518005460d706(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD830U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xDBB0; ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDBB0U)));
    target(self, p0, p1);
}

// RVA 0xDCF0; ?leave_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_leave_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDCF0U)));
    target(self);
}

// RVA 0xDD60; ?enter_os_call@__crt_state_management@@YAXXZ; PDB internal.
inline void crt_state_management_enter_os_call(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD60U)));
    target(self);
}

// RVA 0xE608; ??$?RV<lambda_0ae27a3a962d80f24befdcbee591983d>@@AEAV<lambda_8d0ee55de4b1038c4002e0adecdf1839>@@V<lambda_dc504788e8f1664fe9b84e20bfb512f2>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_0ae27a3a962d80f24befdcbee591983d>@@AEAV<lambda_8d0ee55de4b1038c4002e0adecdf1839>@@$$QEAV<lambda_dc504788e8f1664fe9b84e20bfb512f2>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_0ae27a3a962d80f24befdcbee59_64901f27dd968812(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE608U)));
    target(self, p0, p1, p2);
}

// RVA 0xE674; ??$?RV<lambda_886d6c58226a84441f68b9f2b8217b83>@@AEAV<lambda_ab61a845afdef5b7c387490eaf3616ee>@@V<lambda_f7f22ab5edc0698d5f6905b0d3f44752>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_886d6c58226a84441f68b9f2b8217b83>@@AEAV<lambda_ab61a845afdef5b7c387490eaf3616ee>@@$$QEAV<lambda_f7f22ab5edc0698d5f6905b0d3f44752>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_886d6c58226a84441f68b9f2b82_055aa367a8042605(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE674U)));
    target(self, p0, p1, p2);
}

// RVA 0xE778; ??$?RV<lambda_123965863b7b46a3332720573f9ce793>@@AEAV<lambda_ad52fe89635f51ec3b38e9c3ac6dac81>@@V<lambda_8d528b66de6ae1e796d7f5e3101fca72>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_123965863b7b46a3332720573f9ce793>@@AEAV<lambda_ad52fe89635f51ec3b38e9c3ac6dac81>@@$$QEAV<lambda_8d528b66de6ae1e796d7f5e3101fca72>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_123965863b7b46a3332720573f9_54fd3e5dff447435(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE778U)));
    target(self, p0, p1, p2);
}

// RVA 0xE7DC; ??$?RV<lambda_d8a01803c7231904df012bb083be9e3a>@@AEAV<lambda_b163b37eafe0a13f2c371fafeb0365c9>@@AEAV<lambda_8dff2cf36a5417162780cd64fa2883ef>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_d8a01803c7231904df012bb083be9e3a>@@AEAV<lambda_b163b37eafe0a13f2c371fafeb0365c9>@@AEAV<lambda_8dff2cf36a5417162780cd64fa2883ef>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_d8a01803c7231904df012bb083b_011899eb0744ff3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE7DCU)));
    target(self, p0, p1, p2);
}

// RVA 0xE80C; ??$?RV<lambda_9529fede68560d7205a1271ab16b352e>@@AEAV<lambda_ebf8c556deb379764da826e7bb46e993>@@V<lambda_db92443d3c9ace7c8a20b950bb983b5a>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_9529fede68560d7205a1271ab16b352e>@@AEAV<lambda_ebf8c556deb379764da826e7bb46e993>@@$$QEAV<lambda_db92443d3c9ace7c8a20b950bb983b5a>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_9529fede68560d7205a1271ab16_52cfb0e75448379f(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE80CU)));
    target(self, p0, p1, p2);
}

// RVA 0xE870; ??$?RV<lambda_410d79af7f07d98d83a3f525b3859a53>@@AEAV<lambda_3e16ef9562a7dcce91392c22ab16ea36>@@V<lambda_38119f0e861e05405d8a144b9b982f0a>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_410d79af7f07d98d83a3f525b3859a53>@@AEAV<lambda_3e16ef9562a7dcce91392c22ab16ea36>@@$$QEAV<lambda_38119f0e861e05405d8a144b9b982f0a>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_410d79af7f07d98d83a3f525b38_baff49cf26128782(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE870U)));
    target(self, p0, p1, p2);
}

// RVA 0xE90C; ??$?RV<lambda_efdfa57d1f175319df784efa44bb7b81>@@AEAV<lambda_5f0a4c1567f8adc6734073e5d1e1b35c>@@V<lambda_2e8a7d3640ea6ccb4c2413664c2db6fd>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_efdfa57d1f175319df784efa44bb7b81>@@AEAV<lambda_5f0a4c1567f8adc6734073e5d1e1b35c>@@$$QEAV<lambda_2e8a7d3640ea6ccb4c2413664c2db6fd>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_efdfa57d1f175319df784efa44b_cae012c7726c325f(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE90CU)));
    target(self, p0, p1, p2);
}

// RVA 0xE970; ??$?RV<lambda_2d41944a1d46af3157314b8a01080d33>@@AEAV<lambda_8f455de75cd7d7f24b4096f044d8b9e6>@@V<lambda_aa500f224e6afead328df44964fe2772>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_2d41944a1d46af3157314b8a01080d33>@@AEAV<lambda_8f455de75cd7d7f24b4096f044d8b9e6>@@$$QEAV<lambda_aa500f224e6afead328df44964fe2772>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_2d41944a1d46af3157314b8a010_7fa2f637665d0155(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE970U)));
    target(self, p0, p1, p2);
}

// RVA 0xEA28; ??$?RV<lambda_f2e299630e499de9f9a165e60fcd3db5>@@AEAV<lambda_2ae9d31cdba2644fcbeaf08da7c24588>@@V<lambda_40d01ff24d0e7b3814fdbdcee8eab3c7>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_f2e299630e499de9f9a165e60fcd3db5>@@AEAV<lambda_2ae9d31cdba2644fcbeaf08da7c24588>@@$$QEAV<lambda_40d01ff24d0e7b3814fdbdcee8eab3c7>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_f2e299630e499de9f9a165e60fc_9e0f5b36099793c9(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEA28U)));
    target(self, p0, p1, p2);
}

// RVA 0xEAB4; ??$?RV<lambda_aa87e3671a710a21b5dc78c0bdf72e11>@@AEAV<lambda_92619d2358a28f41a33ba319515a20b9>@@V<lambda_6992ecaafeb10aed2b74cb1fae11a551>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_aa87e3671a710a21b5dc78c0bdf72e11>@@AEAV<lambda_92619d2358a28f41a33ba319515a20b9>@@$$QEAV<lambda_6992ecaafeb10aed2b74cb1fae11a551>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_aa87e3671a710a21b5dc78c0bdf_de1634e786f6a51b(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAB4U)));
    target(self, p0, p1, p2);
}

// RVA 0xEC98; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t______5a0758a4fe544ff0(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC98U)));
    return target(self, p0, p1);
}

// RVA 0xF11C; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____559173ff92949640(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF11CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xF168; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4edc14303581b6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF168U)));
    return target(self);
}

// RVA 0xF280; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e5e9322fe122c791(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF280U)));
    return target(self, p0, p1);
}

// RVA 0xF478; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1513c1b0f1094abb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF478U)));
    return target(self);
}

// RVA 0xF570; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bb6925da5b25b762(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF570U)));
    return target(self);
}

// RVA 0xF9B0; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_b6e31e2f400bc97c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF9B0U)));
    return target(self);
}

// RVA 0x10748; ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10748U)));
    return target(self, p0, p1);
}

// RVA 0x11110; ?release@?$__crt_unique_heap_ptr@DU__crt_internal_free_policy@@@@QEAAXXZ; PDB internal.
inline void crt_unique_heap_ptr_char__struct___crt_internal_free_policy__release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11110U)));
    target(self);
}

// RVA 0x111B4; ?write_character@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_N_WQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111B4U)));
    return target(self, p0, p1);
}

// RVA 0x11478; ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node____39eca0e1551bece4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11478U)));
    target(self, p0, p1);
}

// RVA 0x114D8; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__string_output_adapter_5e02708f5923a931(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x114D8U)));
    return target(self);
}

// RVA 0x11748; ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* formatting_buffer_scratch_data_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11748U)));
    return target(self);
}

// RVA 0x11EE4; ??$?0AEBV?$stream_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__stream_output_adapter_char____cto_d98e76453701e693(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11EE4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x11EE4; ??$?0AEBV?$string_output_adapter@D@__crt_stdio_output@@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@D@1@AEB_KAEBQEBDAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_char__class___crt_stdio_output__string_output_adapter_char____cto_ba345ac8b370882d(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11EE4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x12908; ?initialize@?$dual_state_global@J@__crt_state_management@@QEAAXJ@Z; PDB internal.
inline void dual_state_global_long__initialize(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12908U)));
    target(self, p0);
}

// RVA 0x130B0; ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void c_string_character_source_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x130B0U)));
    target(self, p0);
}

// RVA 0x130D8; ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x130D8U)));
    return target(self, p0, p1);
}

// RVA 0x142EC; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c341f36aa28c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x142ECU)));
    return target(self);
}

// RVA 0x14370; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_053f3232d5092745(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14370U)));
    target(self, p0, p1, p2);
}

// RVA 0x1449C; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f4f01df84dc92ec1(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1449CU)));
    return target(self, p0, p1);
}

// RVA 0x1458C; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_ace89df3c0261a67(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1458CU)));
    return target(self, p0);
}

// RVA 0x1458C; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_6378f0bd0aea55f7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1458CU)));
    return target(self, p0);
}

// RVA 0x14644; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50e4f3af02c42f37(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14644U)));
    return target(self, p0);
}

// RVA 0x1471C; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8401e81a964fb82b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1471CU)));
    return target(self);
}

// RVA 0x147F8; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_40606c449e253132(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x147F8U)));
    return target(self);
}

// RVA 0x149F0; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0b71532e965fb6ac(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x149F0U)));
    return target(self);
}

// RVA 0x14CA0; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f10e53d893376(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14CA0U)));
    return target(self);
}

// RVA 0x14D0C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_983e42fb0d553575(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14D0CU)));
    target(self, p0, p1, p2);
}

// RVA 0x14E28; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_5e20b10079193451(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14E28U)));
    return target(self, p0, p1);
}

// RVA 0x14F14; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561efee53d8914e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14F14U)));
    return target(self);
}

// RVA 0x15068; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_deb4f7a7c4b0f947(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15068U)));
    return target(self, p0);
}

// RVA 0x150D0; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_88b56241306fff7b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x150D0U)));
    return target(self);
}

// RVA 0x1519C; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2f0bc66a9a8e1f22(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1519CU)));
    return target(self);
}

// RVA 0x153BC; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_82c77bb3554aa33c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x153BCU)));
    return target(self);
}

// RVA 0x15654; ?write_character@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NDQEAH@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15654U)));
    return target(self, p0, p1);
}

// RVA 0x156A0; ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void string_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x156A0U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x15748; ??$write_multiple_characters@V?$string_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_2be54b784904f5da(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15748U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x157A8; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__string_output_adapter_ch_f4af5df737e8c9a1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x157A8U)));
    return target(self);
}

// RVA 0x16538; ?get@__crt_deferred_errno_cache@@QEAAAEAHXZ; PDB internal.
[[nodiscard]] inline void* crt_deferred_errno_cache_get(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16538U)));
    return target(self);
}

// RVA 0x177DC; ?validate@?$c_string_character_source@D@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool c_string_character_source_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x177DCU)));
    return target(self);
}

// RVA 0x17808; ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void c_string_character_source_char__unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17808U)));
    target(self, p0);
}

// RVA 0x17858; ?__acrt_stdio_parse_mode_plus@@YA_NAEAU__acrt_stdio_stream_mode@@AEA_N@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_plus(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17858U)));
    return target(p0, p1);
}

// RVA 0x18930; ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int____627b52342a868cbe(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18930U)));
    return target(self, p0, p1);
}

// RVA 0x18AD0; ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18AD0U)));
    return target(self, p0, p1);
}

// RVA 0x18B20; ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_fb07db07a1496e0a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x19014; ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19014U)));
    return target(self, p0, p1);
}

// RVA 0x19014; ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19014U)));
    return target(self, p0, p1);
}

// RVA 0x19068; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_02d31f3eebf84762(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19068U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x19AC4; ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19AC4U)));
    return target(self, p0);
}

// RVA 0x19AC4; ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_int______cdecl____void___int(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19AC4U)));
    return target(self, p0);
}

// RVA 0x19AC4; ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void___void(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19AC4U)));
    return target(self, p0);
}

// RVA 0x19AC4; ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19AC4U)));
    return target(self, p0);
}

// RVA 0x1A628; ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A628U)));
    return target(self, p0, p1);
}

// RVA 0x1A628; ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A628U)));
    return target(self, p0, p1);
}

// RVA 0x1A628; ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____i_523f63cadfc880fc(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A628U)));
    return target(self, p0, p1);
}

// RVA 0x1A628; ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A628U)));
    return target(self, p0, p1);
}

// RVA 0x1A628; ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wch_24911fee2fda37ce(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A628U)));
    return target(self, p0, p1);
}

// RVA 0x1BA88; ??$__crt_time_is_leap_year@H@@YA_NH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_int(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA88U)));
    return target(p0);
}

// RVA 0x1BA88; ??$__crt_time_is_leap_year@J@@YA_NJ@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_long(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA88U)));
    return target(p0);
}

// RVA 0x1BAE4; ??$__crt_time_elapsed_leap_years@H@@YAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___crt_time_elapsed_leap_years_int(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAE4U)));
    return target(p0);
}

// RVA 0x1E338; ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____0b945becd401f9fc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E338U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1EC20; ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EC20U)));
    return target(self, p0, p1);
}

// RVA 0x1F3D4; ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F3D4U)));
    target(self, p0, p1);
}

// RVA 0x1F454; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char_______291e9e982880ff56(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F454U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1F500; ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____vo_3e43891549198764(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F500U)));
    return target(self, p0, p1);
}

// RVA 0x1F854; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___e1f8225f46045d88(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F854U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1FD74; ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_crop_zeroes(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD74U)));
    target(self, p0, p1);
}

// RVA 0x1FF30; ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_f5d0575b7f37213c(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FF30U)));
    target(self, p0, p1);
}

// RVA 0x20004; ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_9008b3e27a0b0c9e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20004U)));
    target(self, p0, p1, p2);
}

// RVA 0x20A98; ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____double___double__long(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20A98U)));
    return target(self, p0, p1);
}

// RVA 0x20CF8; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c421f36aa4090(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20CF8U)));
    return target(self);
}

// RVA 0x20E74; ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_a48401d49c718098(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E74U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x20F38; ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20F38U)));
    return target(self);
}

// RVA 0x21088; ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool scanset_buffer_wchar_t__test(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21088U)));
    return target(self, p0);
}

// RVA 0x210D0; ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* scanset_storage_2__data(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x210D0U)));
    return target(self);
}

// RVA 0x213AC; ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___5a7d7027314e0dd2(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x213ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21484; ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____int___int__void(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21484U)));
    target(self, p0, p1);
}

// RVA 0x38918; ?_GetEstablisherFrame@@YAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z; PDB internal.
[[nodiscard]] inline void* global__GetEstablisherFrame(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38918U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x389EC; ?_GetRangeOfTrysToCheck@@YAPEBU_s_TryBlockMapEntry@@PEA_KPEBU_s_FuncInfo@@HHPEAI2PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline const void* global__GetRangeOfTrysToCheck(void* p0, const void* p1, std::int32_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = const void* (*)(void*, const void*, std::int32_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389ECU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x38B1C; ?__FrameUnwindToEmptyState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
inline void global___FrameUnwindToEmptyState(void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B1CU)));
    target(p0, p1, p2);
}

// RVA 0x38BB4; ?__SehTransFilter@@YAHPEAU_EXCEPTION_POINTERS@@PEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___SehTransFilter(void* p0, void* p1, void* p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BB4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x39B3C; ?_CallMemberFunction0@@YAXPEAXP6AX0@Z@Z; PDB internal.
inline void global__CallMemberFunction0(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39B3CU)));
    target(p0, p1);
}

// RVA 0x39B48; ?_CallMemberFunction1@@YAXPEAXP6AX0@Z0@Z; PDB internal.
inline void global__CallMemberFunction1(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39B48U)));
    target(p0, p1, p2);
}

// RVA 0x39B58; ?_CallMemberFunction2@@YAXPEAXP6AX0@Z0H@Z; PDB internal.
inline void global__CallMemberFunction2(void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39B58U)));
    target(p0, p1, p2, p3);
}

// RVA 0x3BF70; ??4DName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF70U)));
    return target(self, p0);
}

// RVA 0x3C048; ??BUnDecorator@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* UnDecorator_operator_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C048U)));
    return target(self);
}

// RVA 0x3C250; ??YDName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C250U)));
    return target(self, p0);
}

// RVA 0x3C298; ??YDName@@QEAAAEAV0@D@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_3(void* self, std::int8_t p0) {
    using Fn = void* (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C298U)));
    return target(self, p0);
}

// RVA 0x3C324; ??YDName@@QEAAAEAV0@PEBD@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_4(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C324U)));
    return target(self, p0);
}

// RVA 0x3C400; ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z; PDB internal.
[[nodiscard]] inline void* Replicator_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C400U)));
    return target(self, p0);
}

// RVA 0x3C464; ?append@DName@@AEAAXPEAVDNameNode@@@Z; PDB internal.
inline void DName_append(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C464U)));
    target(self, p0);
}

// RVA 0x3D1D8; ?doPchar@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1D8U)));
    target(self, p0, p1);
}

// RVA 0x3F380; ?getLastChar@DNameStatusNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DNameStatusNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F380U)));
    return target(self);
}

// RVA 0x3F3A0; ?getLastChar@charNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t charNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3A0U)));
    return target(self);
}

// RVA 0x3F3B0; ?getLastChar@pDNameNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pDNameNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3B0U)));
    return target(self);
}

// RVA 0x3F3E0; ?getLastChar@pairNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pairNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3E0U)));
    return target(self);
}

// RVA 0x3F420; ?getLastChar@pcharNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pcharNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F420U)));
    return target(self);
}

// RVA 0x3F500; ?getNumberOfDimensions@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getNumberOfDimensions() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F500U)));
    return target();
}

// RVA 0x40808; ?getString@DName@@QEBAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* DName_getString(const void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40808U)));
    return target(self, p0, p1);
}

// RVA 0x408B0; ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* DNameStatusNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408B0U)));
    return target(self, p0, p1);
}

// RVA 0x40900; ?getString@charNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* charNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40900U)));
    return target(self, p0, p1);
}

// RVA 0x40920; ?getString@pDNameNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pDNameNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40920U)));
    return target(self, p0, p1);
}

// RVA 0x40960; ?getString@pairNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pairNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40960U)));
    return target(self, p0, p1);
}

// RVA 0x409C0; ?getString@pcharNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pcharNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x409C0U)));
    return target(self, p0, p1);
}

// RVA 0x41424; ?getTypeEncoding@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getTypeEncoding() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41424U)));
    return target();
}

// RVA 0x41D80; ?length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D80U)));
    return target(self);
}

// RVA 0x41D90; ?length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D90U)));
    return target(self);
}

// RVA 0x41DA0; ?length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41DA0U)));
    return target(self);
}

// RVA 0x41DD0; ?length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41DD0U)));
    return target(self);
}

// RVA 0x41E30; ?length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E30U)));
    return target(self);
}

// RVA 0x432F4; ?__GetCurrentState@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___GetCurrentState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x432F4U)));
    return target(p0, p1, p2);
}

// RVA 0x43324; ?__GetUnwindTryBlock@@YAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___GetUnwindTryBlock(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43324U)));
    return target(p0, p1, p2);
}

// RVA 0x43354; ?__SetState@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void global___SetState(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43354U)));
    target(p0, p1, p2, p3);
}

// RVA 0x43368; ?__SetUnwindTryBlock@@YAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void global___SetUnwindTryBlock(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43368U)));
    target(p0, p1, p2, p3);
}

// RVA 0x433AC; ?__StateFromControlPc@@YAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___StateFromControlPc(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x433ACU)));
    return target(p0, p1);
}

// RVA 0x43D74; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43D74U)));
    target(p0);
}

// RVA 0x4DD58; ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DD58U)));
    return target(self);
}

// RVA 0x4DFB8; ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFB8U)));
    return target(self);
}

// RVA 0x4DFE4; ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFE4U)));
    return target(self);
}

// RVA 0x4E16C; ??$?0AEBV?$stream_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$stream_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_t__b54a558afefc5ec5(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E16CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E16C; ??$?0AEBV?$string_output_adapter@_W@__crt_stdio_output@@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA@AEBV?$string_output_adapter@_W@1@AEB_KAEBQEB_WAEBQEAU__crt_locale_pointers@@AEBQEAD@Z; PDB internal.
inline void standard_base_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_t__ccf9304c580d7fc1(void* self, const void* p0, const void* p1, const void* p2, const void* p3, const void* p4) {
    using Fn = void (*)(void*, const void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E16CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E1F8; ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void string_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E1F8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x4E2A4; ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float___float__short(void* self, void* p0, float p1) {
    using Fn = std::int16_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E2A4U)));
    return target(self, p0, p1);
}

// RVA 0x4E2F0; ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double___double__short(void* self, void* p0, double p1) {
    using Fn = std::int16_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E2F0U)));
    return target(self, p0, p1);
}

// RVA 0x4E33C; ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____double_____short_2aa431aaaf7bf134(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E33CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E390; ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____long_double______8a9224d6bb7140be(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E390U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E3E4; ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3E4U)));
    return target(self, p0, p1);
}

// RVA 0x4E428; ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E428U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E47C; ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E47CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E4CC; ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____float__long___fl_7342c0e437af443e(void* self, void* p0, void* p1, float p2, std::int32_t p3) {
    using Fn = std::int16_t (*)(void*, void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E4CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E530; ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E530U)));
    return target(self, p0, p1);
}

// RVA 0x4E574; ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E574U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E5C8; ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E5C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E618; ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E618U)));
    return target(self, p0, p1);
}

// RVA 0x4E65C; ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____short___lo_8cc333dbbba3f0e2(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E65CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E6B0; ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____long___lon_7117f3a4fdf4b188(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E764; ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___b77ee6d08f146fa4(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E764U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E764; ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___a02ea5cc174259d0(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E764U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E764; ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__cc604eca19ae3586(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E764U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E7C8; ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(void* self, void* p0, std::int32_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E7C8U)));
    return target(self, p0, p1);
}

// RVA 0x4E808; ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf____070d8663327c7a1c(void* self, void* p0, void* p1) {
    using Fn = std::uint16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E808U)));
    return target(self, p0, p1);
}

// RVA 0x4E85C; ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(void* self, void* p0) {
    using Fn = std::uint16_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E85CU)));
    return target(self, p0);
}

// RVA 0x4E8A0; ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E8A0U)));
    return target(self, p0, p1);
}

// RVA 0x4E8F4; ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(void* self, void* p0, std::uint8_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E8F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E944; ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct__ed9cbcfb569735ac(void* self, void* p0, std::uint8_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E944U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E9A4; ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_d152baa10b9e6a8c(void* self, void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E9A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EA08; ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_62cab274f08b0b72(void* self, void* p0, std::uint16_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4EA68; ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA68U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EAC8; ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EAC8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4EB24; ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_loca_6e152e8e4f1931be(void* self, void* p0, std::int32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB24U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4EB80; ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EBCC; ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBCCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EC1C; ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32_____574cf147da6b24ca(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EC6C; ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64_____71cbcdf6eb84a940(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC6CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4ECBC; ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__663c143a51716664(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ECBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4ED0C; ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____i_57daf34415dbc76e(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED0CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4ED5C; ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__54eb5fafdee517a6(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EDAC; ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____i_ae428b68deb84c52(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EDACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4EDFC; ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___21c6cf929159002a(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EDFCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4EEC0; ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_2fc1137e06e4ed46(void* self, const void* p0, std::int32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::int32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4F038; ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F038U)));
    return target(self, p0, p1);
}

// RVA 0x4F0DC; ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_po_c6b8d7fc0c2ec9fe(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F0DC; ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__e40228768163c476(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F0DC; ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt__1d9c064c4595672c(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F0DC; ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCE_bc3dc5397d1cb66e(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F0DC; ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_a1f3c185c51e507a(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F13C; ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float___float__int(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F13CU)));
    return target(self, p0, p1);
}

// RVA 0x4F13C; ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double___double__int(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F13CU)));
    return target(self, p0, p1);
}

// RVA 0x4F13C; ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____float___float__long(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F13CU)));
    return target(self, p0, p1);
}

// RVA 0x4F190; ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(void* self, void* p0, float p1, float p2) {
    using Fn = std::int32_t (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F238; ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(void* self, void* p0, double p1, double p2) {
    using Fn = std::int32_t (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F238U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F5E8; ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F638; ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___c_e452dcd9e43a80be(void* self, void* p0, void* p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F638U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4F92C; ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int____d448ce1c2f5e0a52(void* self, void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F92CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FA64; ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__i_f3b1cd23537bb1a0(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FA64U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4FAD0; ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int_7f440f0eb6a9deb2(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FAD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4FB3C; ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_in_6d40731e74c59ab2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FB3CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FB9C; ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FB9CU)));
    return target(self, p0, p1);
}

// RVA 0x4FBDC; ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FBDCU)));
    return target(self, p0, p1);
}

// RVA 0x4FC1C; ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char__a55dd048acbbabbe(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FC1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FC7C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FC7CU)));
    return target(self, p0, p1);
}

// RVA 0x4FCBC; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_07cd882a7b4a31a6(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FCBCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FD1C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_a2ef19b9caf06a60(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD1CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4FD80; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__813633e45de44e62(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FDE0; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__8afdda2b32e7df4c(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDE0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4FE44; ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE44U)));
    return target(self, p0, p1);
}

// RVA 0x4FE84; ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wc_e7dc9fac4b79180a(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE84U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x50044; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____a232c078705428ba(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50044U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50094; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____afe9a91df09da1c2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50094U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x500F4; ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x500F4U)));
    return target(self, p0, p1);
}

// RVA 0x50134; ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50134U)));
    return target(self, p0, p1);
}

// RVA 0x50174; ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int__2f161ce63b5526be(void* self, void* p0, void* p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50174U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5024C; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t____be2601c0c03b30e0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5024CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5029C; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_co_a0d49d24d3c0c7dc(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5029CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x50360; ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int____ac6f9188202d0ae8(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x503B0; ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int____b583d1659374e44a(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x503B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50400; ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____bfc69f86d75694fe(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50400; ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const__9d28ee73fcf743d6(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50400; ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_929d4ef0a928c154(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50D08; ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____c5a11250522a087a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x50D08; ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_f1da65fef877878a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x50D08; ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_97d40f26a51e0382(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x50D7C; ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D7CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x50D7C; ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wcha_43f5acd4e3e11602(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D7CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x50DDC; ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_1aa7c58341b07186(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50DDCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50E40; ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_809c0a334e9a077e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50E40U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x50F60; ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt__9fef12cbe5714566(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50F60; ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_ac7e4d4a72926908(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50FB0; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_1b69addf0cce42ce(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50FB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51000; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_80e548239af819fa(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51000U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51050; ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_7acfac2bb4b045b6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51050U)));
    return target(self, p0, p1, p2);
}

// RVA 0x510A0; ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_57861cbb260bfe5e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x510F0; ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_826d9a56b68a3658(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51140; ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_3495a0a54b33e296(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51140U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51190; ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_398cbbdde29cff88(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x514E0; ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int___18ccb4c315d9bb3e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x514E0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x51558; ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___c_30c2c9d32be2ce6e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51558U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51558; ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct____321c4379d4a55028(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51558U)));
    return target(self, p0, p1, p2);
}

// RVA 0x515A8; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_7e5ef3b28a7af128(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x515A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x515F8; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_63656f8ef4d4873e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x515F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51648; ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__io_5d4a88c927b246b0(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51648U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51698; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e5c37371904aef42(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51698U)));
    return target(self, p0, p1, p2);
}

// RVA 0x516E8; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_d781343666e1426a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x516E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51738; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e9512720989b838c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51738U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51788; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_c531d82a7bf45026(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51788U)));
    return target(self, p0, p1, p2);
}

// RVA 0x517D8; ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x517D8U)));
    return target(self, p0, p1);
}

// RVA 0x517D8; ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x517D8U)));
    return target(self, p0, p1);
}

// RVA 0x517D8; ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x517D8U)));
    return target(self, p0, p1);
}

// RVA 0x51D4C; ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsi_d9fd605249310252(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D4CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x51D98; ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_2f43d34326771342(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51DE8; ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____stru_53adc8ded0675c0c(void* self, void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DE8U)));
    return target(self, p0, p1);
}

// RVA 0x51E28; ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsig_103e4c1ed554ce34(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E28U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51E78; ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_722f235d7b2fef74(void* self, const void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E78U)));
    return target(self, p0, p1);
}

// RVA 0x51EB8; ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_cc13c53c7950a4c4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51EB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51F08; ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___uns_2e735cf52e56c274(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F08U)));
    return target(self, p0, p1);
}

// RVA 0x51F08; ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int___int__long(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F08U)));
    return target(self, p0, p1);
}

// RVA 0x51F58; ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F58U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51FB4; ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_d87b25ceddedff10(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51FB4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52014; ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_29d293283263c158(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52014U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x52078; ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52078U)));
    return target(self, p0, p1);
}

// RVA 0x520B8; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___7998b8a05db560b4(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x520B8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5211C; ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_5f56c1875ba63650(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5211CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x52180; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____ccda0e2ce549ef5c(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52180U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x521E4; ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x521E4U)));
    return target(self, p0);
}

// RVA 0x52220; ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___flo_4c5fa98b218c6e10(void* self, void* p0, float p1, std::uint32_t p2) {
    using Fn = float (*)(void*, void*, float, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52274; ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__float___flo_e4e10b1fc1ccf61c(void* self, void* p0, float p1, float p2, float p3) {
    using Fn = float (*)(void*, void*, float, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52274U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x522E4; ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____flo_b89bca17a0b567bc(void* self, void* p0, float p1, float p2, void* p3) {
    using Fn = float (*)(void*, void*, float, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x522E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x523A4; ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(void* self, void* p0, float p1, void* p2) {
    using Fn = float (*)(void*, void*, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x523A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x523F8; ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int_41d7536632f3ed98(void* self, const void* p0, float p1, const void* p2, std::int32_t p3) {
    using Fn = float (*)(void*, const void*, float, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x523F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5245C; ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(void* self, const void* p0, const void* p1) {
    using Fn = float (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5245CU)));
    return target(self, p0, p1);
}

// RVA 0x524A8; ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char________e425da25d0d56082(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x524A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52504; ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char______s_edf19ba0e09a0090(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52504U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52570; ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__fe27042cc13b82f6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x525CC; ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__7479ef01eb5f9be8(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x526A8; ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(void* self, void* p0, std::int32_t p1, double p2) {
    using Fn = double (*)(void*, void*, std::int32_t, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x526A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52708; ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52708U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52760; ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___d_046962af0be67fda(void* self, void* p0, double p1, std::uint32_t p2) {
    using Fn = double (*)(void*, void*, double, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52760U)));
    return target(self, p0, p1, p2);
}

// RVA 0x527B4; ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__double___fb73f6fb7f1ae65c(void* self, void* p0, double p1, double p2, double p3) {
    using Fn = double (*)(void*, void*, double, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x527B4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52880; ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52880U)));
    return target(self, p0, p1, p2);
}

// RVA 0x528D4; ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_const_____9b12a808b2dfdb04(void* self, const void* p0, double p1, const void* p2, std::int32_t p3) {
    using Fn = double (*)(void*, const void*, double, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x528D4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52938; ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52938U)));
    return target(self, p0, p1);
}

// RVA 0x52994; ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______7ad27090e80649dc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52994U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52A00; ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___c_282930957f0ec9f4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52A5C; ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_430101b5b91898cc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A5CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52BD0; ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52BD0; ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52BD0; ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52BD0; ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52D40; ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__int______9fcc8dca534a16d8(void* self, void* p0, double p1, double p2, void* p3) {
    using Fn = double (*)(void*, void*, double, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52D40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52DF0; ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______122d5234119ddeae(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52DF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52FD0; ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int___int__char(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FD0U)));
    return target(self, p0, p1);
}

// RVA 0x53010; ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53010U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53084; ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____i_9616579bfb853e0e(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53084U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x530E4; ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int__b7e28ca86023fdca(void* self, void* p0, double p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530E4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5315C; ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5315CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x531AC; ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iob_39df3e3d2f11be06(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x531ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5320C; ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____c_cd0432efaad5930c(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5320CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x53260; ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const____ch_a31af320866d5ac0(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53260U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5337C; ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____stru_6d1e5f834d77a972(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5337CU)));
    return target(self, p0, p1);
}

// RVA 0x53488; ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___6bc4161cc848f2fe(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53488U)));
    return target(self, p0, p1, p2);
}

// RVA 0x534D8; ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e7cfa8e3dcce809e(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x534D8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x535B0; ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___3a378c81702e2398(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x535B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53604; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___9572a339850d220e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53604U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53668; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___b285e139ab66c25e(void* self, const void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53668U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x536D0; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___49d3b2a08f2597ae(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_loc_797c94594c9bba16(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___2db9bd2f6fd02ce2(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_d26ea6724fd9ab54(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___0d51df96de3a9298(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___c_b67cc1162fcb8e86(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53734; ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__8cb7bf29fb33e66c(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53734U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53798; ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_86fe4f5aa543f39e(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53798U)));
    return target(self, p0, p1);
}

// RVA 0x537DC; ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_170f283c8bd7ba2e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x537DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x538E8; ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538E8U)));
    return target(self, p0);
}

// RVA 0x538E8; ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_long______cdecl____void___long(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538E8U)));
    return target(self, p0);
}

// RVA 0x538E8; ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538E8U)));
    return target(self, p0);
}

// RVA 0x538E8; ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char__________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538E8U)));
    return target(self, p0);
}

// RVA 0x538E8; ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538E8U)));
    return target(self, p0);
}

// RVA 0x5392C; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____fc3f0fd81e8a660a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5392CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5397C; ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_68bc22eb8caf1942(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5397CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x539CC; ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_co_22b2a31d6f5f687e(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x539CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x53A1C; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_ff8b54efa0fe5eb2(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53A80; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___77202ec33d193a82(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53AE4; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___01a7f18e42fe643e(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53AE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53BB8; ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const_8379e7c29a42139e(void* self, const void* p0, const void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BB8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x53CA4; ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void____un_2e636218538cafea(void* self, const void* p0, const void* p1, void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53CA4U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x53DF4; ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DF4U)));
    return target(self, p0, p1);
}

// RVA 0x53E34; ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const____45129d7224599a62(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E34U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53E84; ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int__b2e424dc407c3796(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E84U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53EE4; ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar__fef02d6cd27d02e2(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53EE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53F44; ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wcha_567a13fad7c5bb96(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F44U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53F94; ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struc_7ead0999510a5776(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F94U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x53FF4; ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_0e1f1e46b5c74ae8(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53FF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54100; ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t____0e23c9be3eb1f5fc(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x541B8; ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x541B8U)));
    return target(self, p0, p1);
}

// RVA 0x541FC; ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____s_ae30a8435f5e43ba(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x541FCU)));
    return target(self, p0, p1);
}

// RVA 0x54240; ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int_c0eb35c43ae1c6f6(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54240U)));
    return target(self, p0, p1);
}

// RVA 0x5434C; ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type__502339b2edd797e0(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5434CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x543A0; ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__80ee574d0d14b89a(void* self, const void* p0, const void* p1, std::uint32_t p2) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x543A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54404; ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__7aad2d87d64170a6(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54404U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x54478; ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int_c78ed9f397aaf03a(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54478U)));
    target(self, p0, p1, p2);
}

// RVA 0x544C4; ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x544C4U)));
    target(self, p0, p1);
}

// RVA 0x54500; ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char_dc3067b8dafa8a04(void* self, void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54500U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x5455C; ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_e0e6146bc9e09e8e(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5455CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x545C8; ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__bc332f247d4bbf36(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x545C8U)));
    target(self, p0, p1, p2);
}

// RVA 0x54614; ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__6b4050665c3a1fb4(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54614U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x54670; ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointe_1a1044c76e9013c4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54670U)));
    target(self, p0, p1);
}

// RVA 0x546B0; ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x546B0U)));
    target(self, p0, p1);
}

// RVA 0x546F0; ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x546F0U)));
    target(self, p0, p1);
}

// RVA 0x54730; ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54730U)));
    target(self, p0, p1);
}

// RVA 0x54780; ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char______241fb502cd25f418(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54780U)));
    target(self, p0, p1, p2);
}

// RVA 0x547CC; ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const___ff988c892bb6a3f8(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x547CCU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x54838; ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const___fb3aa1262bea9ba6(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54838U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x54894; ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char_b03e625530b8b44e(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54894U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x54900; ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_c_d122afbf8c954344(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54900U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x5495C; ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5495CU)));
    target(self, p0, p1);
}

// RVA 0x5499C; ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t___452f440341b8e8fc(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5499CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x54A08; ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void___void(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A08U)));
    target(self, p0);
}

// RVA 0x54CE0; ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e829c164f36c64ce(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CE0U)));
    return target(self, p0, p1);
}

// RVA 0x54CE0; ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_ffe75bcfcfd8d776(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CE0U)));
    return target(self, p0, p1);
}

// RVA 0x55C20; ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_a4736149b19e94fe(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55C20; ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__9590b9541d5e942a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x55C94; ?_sopen@@YAHQEBDHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__sopen(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C94U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5E1D0; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1D0U)));
    target(self, p0, p1);
}

// RVA 0x5E218; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E218U)));
    target(self, p0, p1);
}

// RVA 0x5E538; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity_2(void* self, bool p0, void* p1) {
    using Fn = void (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E538U)));
    target(self, p0, p1);
}

// RVA 0x5E568; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEAU_LDBL12@@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero_2(void* self, bool p0, void* p1) {
    using Fn = void (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E568U)));
    target(self, p0, p1);
}

// RVA 0x63828; ?release@?$__crt_unique_heap_ptr@DU__crt_public_free_policy@@@@QEAAXXZ; PDB internal.
inline void crt_unique_heap_ptr_char__struct___crt_public_free_policy__release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63828U)));
    target(self);
}

// RVA 0x64570; ??$?RV<lambda_3a04bfe258a31910a526c90b4d849d20>@@AEAV<lambda_1b3ad63c02abf531fe15530b52bade31>@@V<lambda_1755787d260f86bf828f8bf7552b2658>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_3a04bfe258a31910a526c90b4d849d20>@@AEAV<lambda_1b3ad63c02abf531fe15530b52bade31>@@$$QEAV<lambda_1755787d260f86bf828f8bf7552b2658>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_3a04bfe258a31910a526c90b4d84_19f47819a872ee05(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64624; ??$?RV<lambda_96b0dce3ad2a93c5c9ed548730f377b6>@@AEAV<lambda_400f06e00cd32245fa85628833e911d2>@@V<lambda_da1c5379cfd7439e775ba9665cd8bf87>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_96b0dce3ad2a93c5c9ed548730f377b6>@@AEAV<lambda_400f06e00cd32245fa85628833e911d2>@@$$QEAV<lambda_da1c5379cfd7439e775ba9665cd8bf87>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_96b0dce3ad2a93c5c9ed548730f3_3e7535432b3aec3b(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64624U)));
    return target(self, p0, p1, p2);
}

// RVA 0x646D8; ??$?RV<lambda_a59c9183952f290e1f88b0789726fa45>@@AEAV<lambda_6fd52f3c2fb1c47a481b23175379f22a>@@V<lambda_4a930275767fc0415fefcffa3cf2c69f>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a59c9183952f290e1f88b0789726fa45>@@AEAV<lambda_6fd52f3c2fb1c47a481b23175379f22a>@@$$QEAV<lambda_4a930275767fc0415fefcffa3cf2c69f>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_a59c9183952f290e1f88b0789726_b69bab01095a749c(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x646D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6478C; ??$?RV<lambda_d6a03b27cb314eb65d447ab85fffcbf2>@@AEAV<lambda_3e61fc1153d2eec3991e8733eecb5419>@@V<lambda_8d9723598c44aced2bc47669cc68e4e1>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d6a03b27cb314eb65d447ab85fffcbf2>@@AEAV<lambda_3e61fc1153d2eec3991e8733eecb5419>@@$$QEAV<lambda_8d9723598c44aced2bc47669cc68e4e1>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_d6a03b27cb314eb65d447ab85fff_8ae6be98164ca42a(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6478CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x66F10; ?__acrt_stdio_is_initialized@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_is_initialized() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F10U)));
    return target();
}

// RVA 0x670D0; ??$?RV<lambda_bd00b5aa228bd7e7e5b2b5db5fd2933b>@@AEAV<lambda_777d11615145f89ee95b9466d285deeb>@@V<lambda_6e5e48fbd24f9f8f81b203eb3d877683>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_bd00b5aa228bd7e7e5b2b5db5fd2933b>@@AEAV<lambda_777d11615145f89ee95b9466d285deeb>@@$$QEAV<lambda_6e5e48fbd24f9f8f81b203eb3d877683>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_bd00b5aa228bd7e7e5b2b5db5fd2_bc2345605c4392da(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x69340; ??$?RV<lambda_0a55505eb881d180377eb1fc64ffb544>@@AEAV<lambda_862e9a3f04921db6ca1ce3faa2bf3edf>@@V<lambda_c91f0b5e4ab41df1063aa1a95f49bd71>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_0a55505eb881d180377eb1fc64ffb544>@@AEAV<lambda_862e9a3f04921db6ca1ce3faa2bf3edf>@@$$QEAV<lambda_c91f0b5e4ab41df1063aa1a95f49bd71>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_0a55505eb881d180377eb1fc64f_b93d0f901c4917cc(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69340U)));
    target(self, p0, p1, p2);
}

// RVA 0x693D8; ??$?RV<lambda_a48fd90c2dacdd6561e44078457d03a7>@@AEAV<lambda_ebab98244f73a74f49db879bf13fa982>@@V<lambda_8b3bdacfa7480f205f16cb49964db269>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_a48fd90c2dacdd6561e44078457d03a7>@@AEAV<lambda_ebab98244f73a74f49db879bf13fa982>@@$$QEAV<lambda_8b3bdacfa7480f205f16cb49964db269>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_a48fd90c2dacdd6561e44078457_7e66e7082fca9718(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x693D8U)));
    target(self, p0, p1, p2);
}

// RVA 0x6962C; ??$?RV<lambda_63911f43cc86614963252b1f423aad40>@@AEAV<lambda_522ac1b1e1a1180d6f374a882b81d1c8>@@V<lambda_6da5eaf298b4749753c721cc8c61e051>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_63911f43cc86614963252b1f423aad40>@@AEAV<lambda_522ac1b1e1a1180d6f374a882b81d1c8>@@$$QEAV<lambda_6da5eaf298b4749753c721cc8c61e051>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_63911f43cc86614963252b1f423a_7d92327fc86be3f5(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6962CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x699A0; ??$?RV<lambda_a37b2b86f63e897a80ea819b0eb08c01>@@AEAV<lambda_38ce7e780aa69e748d6df282ebc68efe>@@V<lambda_99fb1378e971ab6e7edea83e3a7a83a2>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a37b2b86f63e897a80ea819b0eb08c01>@@AEAV<lambda_38ce7e780aa69e748d6df282ebc68efe>@@$$QEAV<lambda_99fb1378e971ab6e7edea83e3a7a83a2>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_a37b2b86f63e897a80ea819b0eb0_7c632185be933e09(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x699A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A1C4; ??$?RV<lambda_8c7fe0501b21a3d651df18af1281dd99>@@AEAV<lambda_1e7e4d1273646f0421e1a651ace3f6b8>@@V<lambda_c9c67eda4188d8fc3f34e64078023a71>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_8c7fe0501b21a3d651df18af1281dd99>@@AEAV<lambda_1e7e4d1273646f0421e1a651ace3f6b8>@@$$QEAV<lambda_c9c67eda4188d8fc3f34e64078023a71>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_8c7fe0501b21a3d651df18af1281_a22d06cdc5db10bf(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7057C; ?__acrt_stdio_parse_mode_x@@YA_NAEAU__acrt_stdio_stream_mode@@@Z; PDB internal.
[[nodiscard]] inline bool global___acrt_stdio_parse_mode_x(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7057CU)));
    return target(p0);
}

// RVA 0x70638; ??$?RV<lambda_842d9ff0dc9ef11c61343bbaebe7f885>@@AEAV<lambda_c5860995281e5c4ce005b3de8f5874ee>@@V<lambda_d90129c13df834fdcbf8d2b88dafcf2d>@@@?$__crt_seh_guarded_call@X@@QEAAX$$QEAV<lambda_842d9ff0dc9ef11c61343bbaebe7f885>@@AEAV<lambda_c5860995281e5c4ce005b3de8f5874ee>@@$$QEAV<lambda_d90129c13df834fdcbf8d2b88dafcf2d>@@@Z; PDB internal.
inline void crt_seh_guarded_call_void__operator___class__lambda_842d9ff0dc9ef11c61343bbaebe_ccfa7fc60b51941a(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70638U)));
    target(self, p0, p1, p2);
}

// RVA 0x70B60; ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z; PDB internal.
[[nodiscard]] inline bool acrt_stdio_char_traits_char__validate_stream_is_ansi_if_required(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70B60U)));
    return target(p0);
}

// RVA 0x723C0; ??$?RV<lambda_082dd7c0feb7dbdaf245f261e54a6583>@@AEAV<lambda_f3caf1ecae5fe01a9a1a6239afa44510>@@V<lambda_c640b76c0755ae85b317b35c67c61e6b>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_082dd7c0feb7dbdaf245f261e54a6583>@@AEAV<lambda_f3caf1ecae5fe01a9a1a6239afa44510>@@$$QEAV<lambda_c640b76c0755ae85b317b35c67c61e6b>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_082dd7c0feb7dbdaf245f261e54a_d42fd75fb332044d(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x723C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x72430; ??$?RV<lambda_1c23a5dd5e46d7c5fbe45428cfdcd388>@@AEAV<lambda_ad9c22e73f4850e44729a5f831ae9ec1>@@V<lambda_13a597834fd3cef18bd4341e137232db>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_1c23a5dd5e46d7c5fbe45428cfdcd388>@@AEAV<lambda_ad9c22e73f4850e44729a5f831ae9ec1>@@$$QEAV<lambda_13a597834fd3cef18bd4341e137232db>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_1c23a5dd5e46d7c5fbe45428cfdc_31c9046aedb6c1ad(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72430U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75384; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_0d5357399ffbe2c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75384U)));
    return target(self);
}

// RVA 0x753F4; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_dee6286b1b5ba92b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x753F4U)));
    return target(self);
}

// RVA 0x75464; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ee0355b3fa0e7ece(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75464U)));
    return target(self);
}

// RVA 0x754D4; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_cc615a87eb14904f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x754D4U)));
    return target(self);
}

// RVA 0x75544; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_0f1401946dd83bd2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75544U)));
    return target(self);
}

// RVA 0x755B4; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__953b99c4f974e981(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x755B4U)));
    return target(self);
}

// RVA 0x75624; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__5fb40a5414069656(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75624U)));
    return target(self);
}

// RVA 0x760B4; ??$write_floating_point@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_44b505900051d55e(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x760B4U)));
    return target(self, p0);
}

// RVA 0x760F8; ??$write_floating_point@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_69ed003c86d75c5d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x760F8U)));
    return target(self, p0);
}

// RVA 0x76144; ??$write_floating_point@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ad3495de94d05eb8(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76144U)));
    return target(self, p0);
}

// RVA 0x76184; ??$write_floating_point@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____wri_7c3a307f75635ef1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76184U)));
    return target(self, p0);
}

// RVA 0x761C8; ??$write_floating_point@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____wri_6666bcfb11c30bb0(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x761C8U)));
    return target(self, p0);
}

// RVA 0x76214; ??$write_floating_point@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__dcd00540c49c3457(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76214U)));
    return target(self, p0);
}

// RVA 0x76258; ??$write_floating_point@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__98e533384986ff9c(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76258U)));
    return target(self, p0);
}

// RVA 0x7659C; ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7659CU)));
    return target(self);
}

// RVA 0x765DC; ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x765DCU)));
    return target(self);
}

// RVA 0x7661C; ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t stream_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7661CU)));
    return target(self);
}

// RVA 0x76644; ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t stream_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76644U)));
    return target(self);
}

// RVA 0x7677C; ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7677CU)));
    return target(self);
}

// RVA 0x768B8; ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x768B8U)));
    return target(self);
}

// RVA 0x769C4; ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_4a69c6ebf55014f9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x769C4U)));
    return target(self);
}

// RVA 0x76AC4; ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__517300b5c778ca8b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76AC4U)));
    return target(self);
}

// RVA 0x76BC4; ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_c5e1ceca471a26d7(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76BC4U)));
    return target(self, p0, p1);
}

// RVA 0x76C48; ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__5595728d54aa9c59(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C48U)));
    return target(self, p0, p1);
}

// RVA 0x76CCC; ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_9aa20d520bc1abd6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76CCCU)));
    return target(self, p0);
}

// RVA 0x76E4C; ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E4CU)));
    return target(self);
}

// RVA 0x76EA8; ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__a0b93d0fd2e81e11(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76EA8U)));
    return target(self);
}

// RVA 0x76EFC; ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76EFCU)));
    return target(self);
}

// RVA 0x770A8; ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770A8U)));
    target(self);
}

// RVA 0x770D0; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770D0U)));
    target(self, p0);
}

// RVA 0x77108; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77108U)));
    target(self, p0);
}

// RVA 0x77144; ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void stream_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77144U)));
    target(self, p0);
}

// RVA 0x77168; ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void stream_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77168U)));
    target(self, p0);
}

// RVA 0x77194; ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77194U)));
    return target(self);
}

// RVA 0x77194; ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_w_af30ec3d1c206b1c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77194U)));
    return target(self);
}

// RVA 0x77194; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77194U)));
    return target(self);
}

// RVA 0x77194; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77194U)));
    return target(self);
}

// RVA 0x775E0; ??$?RV<lambda_0d412022a4b28cc8a401ea49574e8ae6>@@AEAV<lambda_a775ed57af18ba8e4d5dc780aa9068fe>@@V<lambda_975a71a6baa488a08f4e15f6b0339b9e>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_0d412022a4b28cc8a401ea49574e8ae6>@@AEAV<lambda_a775ed57af18ba8e4d5dc780aa9068fe>@@$$QEAV<lambda_975a71a6baa488a08f4e15f6b0339b9e>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_0d412022a4b28cc8a401ea49574e_683fe3519d1c0e4c(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x775E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77650; ??$?RV<lambda_55577cdf4457e05136e8c1bc6549f697>@@AEAV<lambda_ee59099aa97e0ff6f003b984c1584058>@@V<lambda_cd4250c7ac9eb50c05cf8bb6b444cf42>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_55577cdf4457e05136e8c1bc6549f697>@@AEAV<lambda_ee59099aa97e0ff6f003b984c1584058>@@$$QEAV<lambda_cd4250c7ac9eb50c05cf8bb6b444cf42>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_55577cdf4457e05136e8c1bc6549_38b625a4a75163aa(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77650U)));
    return target(self, p0, p1, p2);
}

// RVA 0x776C0; ??$?RV<lambda_74b93660f2d9eb3fb15c5de9eff9db7b>@@AEAV<lambda_32f117a32e8f8eb613cbf2ca819ed45e>@@V<lambda_7322894ee7c8a2d41153fedefeab09e3>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_74b93660f2d9eb3fb15c5de9eff9db7b>@@AEAV<lambda_32f117a32e8f8eb613cbf2ca819ed45e>@@$$QEAV<lambda_7322894ee7c8a2d41153fedefeab09e3>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_74b93660f2d9eb3fb15c5de9eff9_2cc12cdf092e97b8(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x776C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77730; ??$?RV<lambda_a62c933ada0517137acf5807a1eeac1f>@@AEAV<lambda_a31071773b9a94e445cbd5d04ef99106>@@V<lambda_56065050dbf3ada7e59a83db45153de3>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_a62c933ada0517137acf5807a1eeac1f>@@AEAV<lambda_a31071773b9a94e445cbd5d04ef99106>@@$$QEAV<lambda_56065050dbf3ada7e59a83db45153de3>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_a62c933ada0517137acf5807a1ee_c64c8379e4cedde9(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77730U)));
    return target(self, p0, p1, p2);
}

// RVA 0x777A0; ??$?RV<lambda_d1aaa8c864b24422b55e9201296d78b9>@@AEAV<lambda_a2288fdbbd702c8f223b438290af01a4>@@V<lambda_4f4c57057ae4c2bc431a3fc6ace2791f>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d1aaa8c864b24422b55e9201296d78b9>@@AEAV<lambda_a2288fdbbd702c8f223b438290af01a4>@@$$QEAV<lambda_4f4c57057ae4c2bc431a3fc6ace2791f>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_d1aaa8c864b24422b55e9201296d_3b9e8e6dfd87e738(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77810; ??$?RV<lambda_e823f95267a816de70ce630183b86bc2>@@AEAV<lambda_7e489fec146d5348dbc86d3cce37c1b5>@@V<lambda_57931389d27d3dce8b0bd13c3d0d8333>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_e823f95267a816de70ce630183b86bc2>@@AEAV<lambda_7e489fec146d5348dbc86d3cce37c1b5>@@$$QEAV<lambda_57931389d27d3dce8b0bd13c3d0d8333>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_e823f95267a816de70ce630183b8_bcb3d48fac025697(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77810U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77C60; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_230a4eff9ed83e97(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C60U)));
    return target(self, p0);
}

// RVA 0x77C60; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ce8d009fb719e80a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C60U)));
    return target(self, p0);
}

// RVA 0x77C60; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_66b940953b39c26f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C60U)));
    return target(self, p0);
}

// RVA 0x77CF4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_be04aa4af4aacb7f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CF4U)));
    return target(self, p0);
}

// RVA 0x77CF4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_2d296d35855ab204(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CF4U)));
    return target(self, p0);
}

// RVA 0x77CF4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_bdeae13bfae2411f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CF4U)));
    return target(self, p0);
}

// RVA 0x77D8C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_9c0e9ec03dec0180(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D8CU)));
    return target(self, p0);
}

// RVA 0x77D8C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_9a124e5891f6e65f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D8CU)));
    return target(self, p0);
}

// RVA 0x77D8C; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_1b75783930361320(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D8CU)));
    return target(self, p0);
}

// RVA 0x77E24; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a092e6f88e125fee(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E24U)));
    return target(self, p0);
}

// RVA 0x77E24; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_a68331a2dc72071b(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E24U)));
    return target(self, p0);
}

// RVA 0x77E24; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_0498900f28fea0c6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E24U)));
    return target(self, p0);
}

// RVA 0x77EB8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_8caefd66e840c1d6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EB8U)));
    return target(self, p0);
}

// RVA 0x77EB8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_555b0bac0ea3a399(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EB8U)));
    return target(self, p0);
}

// RVA 0x77EB8; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_635429c65ebca2b6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EB8U)));
    return target(self, p0);
}

// RVA 0x77F50; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_156b219ad8a5fdf2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F50U)));
    return target(self, p0);
}

// RVA 0x77F50; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e3cd0605180e1dbf(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F50U)));
    return target(self, p0);
}

// RVA 0x77F50; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_f6874ad48b91c8ca(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F50U)));
    return target(self, p0);
}

// RVA 0x77FE0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_099d5e0eadda5dd6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FE0U)));
    return target(self, p0);
}

// RVA 0x77FE0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f8daed50695b8c21(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FE0U)));
    return target(self, p0);
}

// RVA 0x77FE0; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_c736f1d3ab1c601e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FE0U)));
    return target(self, p0);
}

// RVA 0x78074; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_48200b89fb9b326e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78074U)));
    return target(self, p0);
}

// RVA 0x78074; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_f3047e0329c6330f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78074U)));
    return target(self, p0);
}

// RVA 0x78074; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_6706265de3cc1e0e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78074U)));
    return target(self, p0);
}

// RVA 0x7810C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_7e59f2ac493ceff7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7810CU)));
    return target(self, p0);
}

// RVA 0x7810C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_dec5a5fca2b53b48(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7810CU)));
    return target(self, p0);
}

// RVA 0x7810C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_490604fce1f3d59f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7810CU)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_96238683f8f8888c(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_72ef08d11b29db2d(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_1862f827c1f4a0d4(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1974409e351671eb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_2420c3ab85e7d2f0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x78234; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_78a28e7532c55523(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78234U)));
    return target(self, p0);
}

// RVA 0x782C8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f05e955141912945(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782C8U)));
    return target(p0);
}

// RVA 0x782C8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c6b2c9e461534e1c(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782C8U)));
    return target(p0);
}

// RVA 0x782C8; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_b5b20eac7cb59125(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782C8U)));
    return target(p0);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____44e25264321f4bb7(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____deb5d1fbaa9299aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____266ab3ed031a4c47(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_70a05685218380a1(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e52d0ea74eab2f78(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e3b0fffd155dbbef(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x782F8; ??$type_case_integer_parse_into_buffer@I@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_3d072438596afc0a(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782F8U)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_4ce8ac8f45b019c3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c694d7eebe2f69aa(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_eaf50c3921f483f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_07bd499e07836709(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_b2d166e565c497f0(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_044d8e90a64080f3(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x7838C; ??$type_case_integer_parse_into_buffer@I@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXII_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_c20eeede4a6f6eea(void* self, std::uint32_t p0, std::uint32_t p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7838CU)));
    target(self, p0, p1, p2);
}

// RVA 0x784C4; ??$write_multiple_characters@V?$stream_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_91ad12e8f275c0b1(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784C4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x7852C; ??$write_multiple_characters@V?$stream_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$stream_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__stream_out_aa3272cfebf01797(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7852CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x78594; ??$write_multiple_characters@V?$string_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$string_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__string_out_6644d16f04d889d2(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78594U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x78DC4; ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_force_decimal_point(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78DC4U)));
    target(self, p0, p1);
}

// RVA 0x78F64; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0469bfa4e74b0728(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F64U)));
    return target(self);
}

// RVA 0x79208; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e8faf06e2ea0bb57(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79208U)));
    return target(self);
}

// RVA 0x79558; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5d28150cd4b2f0c2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79558U)));
    return target(self);
}

// RVA 0x797EC; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8fdb0249e8bde71d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x797ECU)));
    return target(self);
}

// RVA 0x79B30; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_e8a997d8c01190f0(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79B30U)));
    return target(self);
}

// RVA 0x79D84; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_484f285a1812d30f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D84U)));
    return target(self);
}

// RVA 0x7A088; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_087c288729990ea6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A088U)));
    return target(self);
}

// RVA 0x7A2CC; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_cecfb9e8a9de94bd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A2CCU)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1394901b36fc81a9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_c12517ae406a0272(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_cb6c5e9e3ec54b61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_5522fcd14a017371(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f8a6d2662a34438(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5C8; ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7cdff3f93ddeee91(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5C8U)));
    return target(self);
}

// RVA 0x7A5E8; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3621fc2dce9e476f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5E8U)));
    return target(self);
}

// RVA 0x7A5E8; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34c9550853b7eed1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5E8U)));
    return target(self);
}

// RVA 0x7A76C; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1c1be6f95b6f82f8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A76CU)));
    return target(self);
}

// RVA 0x7A8F0; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b488612a3c726c5e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A8F0U)));
    return target(self);
}

// RVA 0x7AA74; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_bbb55ef774926500(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AA74U)));
    return target(self);
}

// RVA 0x7AC1C; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a5b0ec59ede02e27(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AC1CU)));
    return target(self);
}

// RVA 0x7AC1C; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_3b70d640e193094d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AC1CU)));
    return target(self);
}

// RVA 0x7ADC4; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e539c9cd94e8787e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ADC4U)));
    return target(self);
}

// RVA 0x7AF6C; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaaaa01129b943ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF6CU)));
    return target(self);
}

// RVA 0x7AF6C; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3091490f2ac3f1a8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF6CU)));
    return target(self);
}

// RVA 0x7B1AC; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d4219b11b60f4721(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B1ACU)));
    return target(self);
}

// RVA 0x7B400; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b55a752362834e1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B400U)));
    return target(self);
}

// RVA 0x7B64C; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_76eaf30fd1e78c59(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B64CU)));
    return target(self);
}

// RVA 0x7B900; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_008470422e440596(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B900U)));
    return target(self);
}

// RVA 0x7B900; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_4bb90a05a337c5fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B900U)));
    return target(self);
}

// RVA 0x7BB9C; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e971ddc6bddc833f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB9CU)));
    return target(self);
}

// RVA 0x7BE44; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4799b8eb52bc660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE44U)));
    return target(self);
}

// RVA 0x7BE44; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf478150a2bf3a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE44U)));
    return target(self);
}

// RVA 0x7BE44; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50100f13ff7f3f40(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE44U)));
    return target(self);
}

// RVA 0x7BF50; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7834bb54b660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF50U)));
    return target(self);
}

// RVA 0x7BF50; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dc6598fb39562(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF50U)));
    return target(self);
}

// RVA 0x7BF50; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e9038ad0cba0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF50U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9b6ccd8f2b5f3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af070a046cff07a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_822689b7775a163d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795702922fda6a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ec51430355aa1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C064; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_6907e893520dc671(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C064U)));
    return target(self);
}

// RVA 0x7C0E8; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479968eb52bbde1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0E8U)));
    return target(self);
}

// RVA 0x7C0E8; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf4e8150a2cb1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0E8U)));
    return target(self);
}

// RVA 0x7C0E8; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104a13ff7fa381(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0E8U)));
    return target(self);
}

// RVA 0x7C2E8; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9efccd8f316ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2E8U)));
    return target(self);
}

// RVA 0x7C2E8; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0723046cff321e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2E8U)));
    return target(self);
}

// RVA 0x7C2E8; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226aeb7775a551c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2E8U)));
    return target(self);
}

// RVA 0x7C2E8; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795892922fdd11e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2E8U)));
    return target(self);
}

// RVA 0x7C48C; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7334bb54ade1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C48CU)));
    return target(self);
}

// RVA 0x7C48C; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613ddd598fb3bc77(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C48CU)));
    return target(self);
}

// RVA 0x7C48C; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e4038ad0c321(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C48CU)));
    return target(self);
}

// RVA 0x7C6B0; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____540f3af222e811b4(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6B0U)));
    return target(self, p0);
}

// RVA 0x7C6B0; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ff5e31924b3cc582(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6B0U)));
    return target(self, p0);
}

// RVA 0x7C6B0; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_79b7a6c3bdf76994(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6B0U)));
    return target(self, p0);
}

// RVA 0x7C794; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_86d3fe749cc43a3b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C794U)));
    return target(self, p0);
}

// RVA 0x7C794; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_73a00703987b71ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C794U)));
    return target(self, p0);
}

// RVA 0x7C794; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_2b006d78952468d1(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C794U)));
    return target(self, p0);
}

// RVA 0x7C794; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f3845d9bc26d8ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C794U)));
    return target(self, p0);
}

// RVA 0x7C840; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fcc957671ba581b4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C840U)));
    return target(self, p0);
}

// RVA 0x7C840; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_beae0122c3c9833a(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C840U)));
    return target(self, p0);
}

// RVA 0x7C840; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_96e343f933b56ff4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C840U)));
    return target(self, p0);
}

// RVA 0x7C9A0; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_03e57f3dba35847b(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    return target(self, p0, p1);
}

// RVA 0x7C9A0; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d896ca37dcd737cb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    return target(self, p0, p1);
}

// RVA 0x7C9A0; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8ab5bf5743574795(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    return target(self, p0, p1);
}

// RVA 0x7C9A0; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_d42f090e00829ecb(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    return target(self, p0, p1);
}

// RVA 0x7CB00; ?type_case_integer@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_084e42ec606e78c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB00U)));
    return target(self, p0, p1);
}

// RVA 0x7CB00; ?type_case_integer@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9168754225c0ec06(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB00U)));
    return target(self, p0, p1);
}

// RVA 0x7CB00; ?type_case_integer@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_a27d624d15a86304(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB00U)));
    return target(self, p0, p1);
}

// RVA 0x7CCA4; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6c34bb54a1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCA4U)));
    return target(self);
}

// RVA 0x7CCA4; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dd2598fb3a9c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCA4U)));
    return target(self);
}

// RVA 0x7CCA4; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972dd038ad0b73c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCA4U)));
    return target(self);
}

// RVA 0x7CDB4; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479848eb52b9f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDB4U)));
    return target(self);
}

// RVA 0x7CDB4; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf608150a2e9b5(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDB4U)));
    return target(self);
}

// RVA 0x7CDB4; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50103813ff7f84eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDB4U)));
    return target(self);
}

// RVA 0x7CED4; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6134bb548f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CED4U)));
    return target(self);
}

// RVA 0x7CED4; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613def598fb3db0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CED4U)));
    return target(self);
}

// RVA 0x7CED4; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972d2038ad0a48b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CED4U)));
    return target(self);
}

// RVA 0x7D02C; ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_bcfb282c6235b65b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D02CU)));
    return target(self);
}

// RVA 0x7D02C; ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ec2e8445ccba0666(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D02CU)));
    return target(self);
}

// RVA 0x7D02C; ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_2cd75e605d047e83(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D02CU)));
    return target(self);
}

// RVA 0x7D118; ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_6801cc8718816833(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D118U)));
    return target(self);
}

// RVA 0x7D118; ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_e1bc3df490befa98(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D118U)));
    return target(self);
}

// RVA 0x7D118; ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_c58c939d26027493(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D118U)));
    return target(self);
}

// RVA 0x7D208; ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_afde21e3b1b8faec(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D208U)));
    return target(self);
}

// RVA 0x7D208; ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_eec4c45072d8a103(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D208U)));
    return target(self);
}

// RVA 0x7D208; ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_2d3a57b00318140c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D208U)));
    return target(self);
}

// RVA 0x7D2F8; ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2F8U)));
    return target(self);
}

// RVA 0x7D32C; ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D32CU)));
    return target(self);
}

// RVA 0x7D3A0; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_dbd260ac6bb0ac2e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3A0U)));
    return target(self);
}

// RVA 0x7D3A0; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_0879a33741b1df37(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3A0U)));
    return target(self);
}

// RVA 0x7D3A0; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_8c56e1644580b356(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3A0U)));
    return target(self);
}

// RVA 0x7D4D8; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_68b8e4371a2109e6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D4D8U)));
    return target(self);
}

// RVA 0x7D4D8; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_04c71a8b8e7f89d1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D4D8U)));
    return target(self);
}

// RVA 0x7D4D8; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_35440de4eee23dc6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D4D8U)));
    return target(self);
}

// RVA 0x7D618; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__console_output_adapter_c_b8c05d0482f8c067(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D618U)));
    return target(self);
}

// RVA 0x7D618; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_char__class___crt_stdio_output__stream_output_adapter_ch_fd8a67bc1981f6be(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D618U)));
    return target(self);
}

// RVA 0x7D618; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__console_output_adapte_289ac7759a24b943(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D618U)));
    return target(self);
}

// RVA 0x7D618; ?validate_and_update_state_at_end_of_format_string@?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_validation_base_wchar_t__class___crt_stdio_output__stream_output_adapter_a282b7a158d01f8c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D618U)));
    return target(self);
}

// RVA 0x7D64C; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_b41abfe5431d03e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D64CU)));
    return target(self);
}

// RVA 0x7D6DC; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_d73fa147ffabfab8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D6DCU)));
    return target(self);
}

// RVA 0x7D76C; ?write_character@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z; PDB internal.
inline void stream_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D76CU)));
    target(self, p0, p1);
}

// RVA 0x7D7B8; ?write_character@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z; PDB internal.
inline void stream_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D7B8U)));
    target(self, p0, p1);
}

// RVA 0x7D808; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_8454d4a30fda64c3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D808U)));
    return target(self, p0);
}

// RVA 0x7D808; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_267a24ebdccc393c(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D808U)));
    return target(self, p0);
}

// RVA 0x7D808; ?write_stored_string_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1647e8793f410b59(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D808U)));
    return target(self, p0);
}

// RVA 0x7D8F0; ?write_stored_string_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fc593eb1f32a91a6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D8F0U)));
    return target(self, p0);
}

// RVA 0x7D9C0; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_9c7d5acae025d07b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D9C0U)));
    return target(self, p0);
}

// RVA 0x7D9C0; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_976588a456511764(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D9C0U)));
    return target(self, p0);
}

// RVA 0x7D9C0; ?write_stored_string_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a6660ca5d858092d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D9C0U)));
    return target(self, p0);
}

// RVA 0x7DA7C; ?write_stored_string_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e3d8c3e067240e86(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DA7CU)));
    return target(self, p0);
}

// RVA 0x7DB2C; ?write_string@?$stream_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void stream_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB2CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x7DBE4; ?write_string@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void stream_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBE4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x7E080; ??$?RV<lambda_047e091329b3cc2dd92c1150cfbc4be8>@@AEAV<lambda_3126a0d026c48c72336a1719c85146ae>@@V<lambda_8e8daf2dfdb49c56842017fc8f5e8e6a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_047e091329b3cc2dd92c1150cfbc4be8>@@AEAV<lambda_3126a0d026c48c72336a1719c85146ae>@@$$QEAV<lambda_8e8daf2dfdb49c56842017fc8f5e8e6a>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_047e091329b3cc2dd92c1150cfbc_6a2db1936c6c1d61(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E080U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E380; ??$?RV<lambda_2f83a2a1986a37a798595b5ae3dfb15a>@@AEAV<lambda_65123f7c9d6f4a18edfa2b860f737003>@@V<lambda_39f88bc36d3cf8c3d3f84f87ff1ba7e6>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_2f83a2a1986a37a798595b5ae3dfb15a>@@AEAV<lambda_65123f7c9d6f4a18edfa2b860f737003>@@$$QEAV<lambda_39f88bc36d3cf8c3d3f84f87ff1ba7e6>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_2f83a2a1986a37a798595b5ae3df_8e38a6f4813984a3(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E644; ??$?RV<lambda_1c6ca64d9ae1cace63c84520b332f29a>@@AEAV<lambda_310477c8b9c73405e9396a64630870ce>@@V<lambda_f40f30ba3dc10a24f20dfcf11c9cb86d>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_1c6ca64d9ae1cace63c84520b332f29a>@@AEAV<lambda_310477c8b9c73405e9396a64630870ce>@@$$QEAV<lambda_f40f30ba3dc10a24f20dfcf11c9cb86d>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_1c6ca64d9ae1cace63c84520b332_9026d39acec3d8d4(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E644U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E6D0; ??$?RV<lambda_d265a56fd53178511ad8d53ccbe8cacc>@@AEAV<lambda_e7c03df1dbe441d4546fa0d4addf2a3b>@@V<lambda_2bb2bbfcf70780ed7695a5eb217f139a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_d265a56fd53178511ad8d53ccbe8cacc>@@AEAV<lambda_e7c03df1dbe441d4546fa0d4addf2a3b>@@$$QEAV<lambda_2bb2bbfcf70780ed7695a5eb217f139a>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_d265a56fd53178511ad8d53ccbe8_fde19e98d1f930ce(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E6D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E8B0; ??$?RV<lambda_6e22d46d67e7917d5b113de3c7b220c9>@@AEAV<lambda_0e390f7c37d3744d79bcfd410ba158da>@@V<lambda_b9da3420dce65e82bb3b571c3db00168>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_6e22d46d67e7917d5b113de3c7b220c9>@@AEAV<lambda_0e390f7c37d3744d79bcfd410ba158da>@@$$QEAV<lambda_b9da3420dce65e82bb3b571c3db00168>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_6e22d46d67e7917d5b113de3c7b2_8711d0c447d8d120(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E8B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F33C; ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F33CU)));
    return target(p0);
}

// RVA 0x7F394; ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F394U)));
    return target(p0);
}

// RVA 0x81570; ?__crt_time_is_day_valid@@YA_NHHH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_day_valid(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = bool (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81570U)));
    return target(p0, p1, p2);
}

// RVA 0x96624; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a6d82d33d76f2ec8(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96624U)));
    return target(self, p0);
}

// RVA 0x96624; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_262babab585e2491(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96624U)));
    return target(self, p0);
}

// RVA 0x96624; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_d76d169883a6b090(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96624U)));
    return target(self, p0);
}

// RVA 0x966B8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_f382ea7a7092306f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x966B8U)));
    return target(self, p0);
}

// RVA 0x966B8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_d58e3204e18a014a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x966B8U)));
    return target(self, p0);
}

// RVA 0x966B8; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_ecc407ff8eda8da7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x966B8U)));
    return target(self, p0);
}

// RVA 0x9674C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_3c7d5f8d2c40b3f7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9674CU)));
    return target(self, p0);
}

// RVA 0x9674C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_6a011c5839b461a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9674CU)));
    return target(self, p0);
}

// RVA 0x9674C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_af231a0e7e945157(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9674CU)));
    return target(self, p0);
}

// RVA 0x967E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_953fcb4f2f453eef(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x967E4U)));
    return target(self, p0);
}

// RVA 0x967E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_b6c3a175e1b8b5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x967E4U)));
    return target(self, p0);
}

// RVA 0x967E4; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_4e19bc6c8f6fdd8f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x967E4U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f49a410a6759f924(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c8e2f4cb2d0ce2bb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_9181f072c7739744(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_4db5fe0effdfdd73(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_1b0d7b371b0ea572(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x96914; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_ef18c346eae81993(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96914U)));
    return target(self, p0);
}

// RVA 0x969AC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_42086a3ec4f992a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x969ACU)));
    return target(self, p0);
}

// RVA 0x969AC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_230a7f9691bd1f05(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x969ACU)));
    return target(self, p0);
}

// RVA 0x969AC; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e6168103d53bd488(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x969ACU)));
    return target(self, p0);
}

// RVA 0x96A40; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_b226aba0a2ecacd9(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96A40U)));
    return target(p0);
}

// RVA 0x96A40; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f90fac910afa29f8(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96A40U)));
    return target(p0);
}

// RVA 0x96A40; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_035dbbb71c255a81(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96A40U)));
    return target(p0);
}

// RVA 0x96B14; ??$write_multiple_characters@V?$console_output_adapter@D@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@D@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_cf513b492f3b79b0(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96B14U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x96B6C; ??$write_multiple_characters@V?$console_output_adapter@_W@__crt_stdio_output@@D@__crt_stdio_output@@YAXAEBV?$console_output_adapter@_W@0@DHQEAH@Z; PDB internal.
inline void crt_stdio_output_write_multiple_characters_class___crt_stdio_output__console_ou_12ded2bbe57e6eb4(void* self, const void* p0, std::int8_t p1, std::int32_t p2, const void* p3) {
    using Fn = void (*)(void*, const void*, std::int8_t, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96B6CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____356d7c20675ee691(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b4fee95e8021acd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____6abc83e0ac8471a1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_51ba1fe712cd59b3(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_b9f44426ba8945e2(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_76b8c3dd8d755629(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96CE0; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_a5c6aef4257ee074(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE0U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ca3ad9ae01c9db9d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5e8a050a67257cd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_997ee3c54cae200d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6c26224d15aea43b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_902c673f266d6a1a(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_820a8690eb998d0d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96D98; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bf6310fe2b472f14(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96D98U)));
    return target(self, p0);
}

// RVA 0x96E4C; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____4ca5b571d3724d0a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96E4CU)));
    return target(self);
}

// RVA 0x970D4; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____d87e9ec2f8e34f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x970D4U)));
    return target(self);
}

// RVA 0x97408; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____47c667fb8f67d73a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97408U)));
    return target(self);
}

// RVA 0x97680; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_aa4bf4697381ec96(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97680U)));
    return target(self);
}

// RVA 0x978AC; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_2381f711fcb53f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x978ACU)));
    return target(self);
}

// RVA 0x97B94; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_278258662738dfa6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97B94U)));
    return target(self);
}

// RVA 0x97DB0; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____199455159b850b29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97DB0U)));
    return target(self);
}

// RVA 0x97DB0; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____455da1cc8290b7d9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97DB0U)));
    return target(self);
}

// RVA 0x97F34; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____1eb6217245f1593e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97F34U)));
    return target(self);
}

// RVA 0x980B8; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd878f1b8361493e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x980B8U)));
    return target(self);
}

// RVA 0x98260; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c6771d6e76e96a3d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98260U)));
    return target(self);
}

// RVA 0x98260; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ac3fd6ade496fa4d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98260U)));
    return target(self);
}

// RVA 0x98408; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a8990920bcaa99d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98408U)));
    return target(self);
}

// RVA 0x98408; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____40ef75d3596ef4e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98408U)));
    return target(self);
}

// RVA 0x98624; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____22ed356b6ee3b0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98624U)));
    return target(self);
}

// RVA 0x98858; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_01bea314ac53a0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98858U)));
    return target(self);
}

// RVA 0x98AF4; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c41d31329db9f68c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98AF4U)));
    return target(self);
}

// RVA 0x98AF4; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_bc880a72a63bb6fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98AF4U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758224a084566f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda79969f17ae53f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811858532d83365(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed41dfee9e7417(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561ef9e53d890c61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98D78; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c1d1f36aa01b1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D78U)));
    return target(self);
}

// RVA 0x98DEC; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50759b24a08480ea(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DECU)));
    return target(self);
}

// RVA 0x98DEC; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7d269f17b461a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DECU)));
    return target(self);
}

// RVA 0x98DEC; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ba8532d88d74(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DECU)));
    return target(self);
}

// RVA 0x98DEC; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6adfee9eb9c2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98DECU)));
    return target(self);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____ba235cb8dd897f17(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____017663cca6c800a7(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1dabd672df0baba9(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_92a8f9ce5a3500cf(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2ad7e5dcb81993a5(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x98F70; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_67ca4eb2b4ee0475(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F70U)));
    return target(self, p0);
}

// RVA 0x9901C; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d479837024f28f1f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9901CU)));
    return target(self, p0, p1);
}

// RVA 0x9901C; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____d78c59349f8b4c4f(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9901CU)));
    return target(self, p0, p1);
}

// RVA 0x9901C; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34f6ca4f9770fa8d(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9901CU)));
    return target(self, p0, p1);
}

// RVA 0x9901C; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5c12e3dec1c5a197(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9901CU)));
    return target(self, p0, p1);
}

// RVA 0x99178; ?type_case_integer@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5f94267767b108c4(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99178U)));
    return target(self, p0, p1);
}

// RVA 0x99178; ?type_case_integer@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_a07e66cecd80032e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99178U)));
    return target(self, p0, p1);
}

// RVA 0x99178; ?type_case_integer@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_63e5db008b24bc64(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99178U)));
    return target(self, p0, p1);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758e24a0846ad3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c569f17b3003(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811b18532d87e29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6ddfee9ebedb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f0de53d892e5d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c511f36aa5a0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9eaccd8f30e4f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af071e046cff299f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226b5b7775a6101(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795842922fdc89f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ed91430357c9d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x99314; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69081c93520e1ecd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99314U)));
    return target(self);
}

// RVA 0x993A4; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4798f8eb52bb1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x993A4U)));
    return target(self);
}

// RVA 0x993A4; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf538150a2d39e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x993A4U)));
    return target(self);
}

// RVA 0x993A4; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104313ff7f979c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x993A4U)));
    return target(self);
}

// RVA 0x994B0; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5075a924a08498b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994B0U)));
    return target(self);
}

// RVA 0x994B0; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c069f17b2784(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994B0U)));
    return target(self);
}

// RVA 0x994B0; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ac8532d875aa(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994B0U)));
    return target(self);
}

// RVA 0x994B0; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed58dfee9e9b2c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994B0U)));
    return target(self);
}

// RVA 0x99534; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9ddccd8f2f838(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99534U)));
    return target(self);
}

// RVA 0x99534; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0731046cff49e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99534U)));
    return target(self);
}

// RVA 0x99534; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226a0b7775a3d52(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99534U)));
    return target(self);
}

// RVA 0x99534; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795972922fde8e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99534U)));
    return target(self);
}

// RVA 0x995FC; ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_8f38b50a5019b1a4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x995FCU)));
    return target(self);
}

// RVA 0x995FC; ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_5dbb9425052b7481(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x995FCU)));
    return target(self);
}

// RVA 0x995FC; ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_296b388611bb23fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x995FCU)));
    return target(self);
}

// RVA 0x99730; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_87ecb48e9df0acc0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99730U)));
    return target(self);
}

// RVA 0x99730; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_83dd33206d23cfe7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99730U)));
    return target(self);
}

// RVA 0x99730; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_62d89df525504e58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99730U)));
    return target(self);
}

// RVA 0x99730; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f21bccf853e3fc9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99730U)));
    return target(self);
}

// RVA 0x997C0; ?write_character@?$console_output_adapter@D@__crt_stdio_output@@QEBAXDQEAH@Z; PDB internal.
inline void console_output_adapter_char__write_character(const void* self, std::int8_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::int8_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x997C0U)));
    target(self, p0, p1);
}

// RVA 0x997E8; ?write_character@?$console_output_adapter@_W@__crt_stdio_output@@QEBAX_WQEAH@Z; PDB internal.
inline void console_output_adapter_wchar_t__write_character(const void* self, std::uint16_t p0, const void* p1) {
    using Fn = void (*)(const void*, std::uint16_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x997E8U)));
    target(self, p0, p1);
}

// RVA 0x99818; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____e4dce0a1d5f60991(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99818U)));
    return target(self, p0);
}

// RVA 0x99818; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b666ee5536a68346(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99818U)));
    return target(self, p0);
}

// RVA 0x99818; ?write_stored_string_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____130626ce21426e41(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99818U)));
    return target(self, p0);
}

// RVA 0x998EC; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d2ae5e5c219a351d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x998ECU)));
    return target(self, p0);
}

// RVA 0x998EC; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c642f88b9971f346(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x998ECU)));
    return target(self, p0);
}

// RVA 0x998EC; ?write_stored_string_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_1a346eb08a79c22d(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x998ECU)));
    return target(self, p0);
}

// RVA 0x9999C; ?write_string@?$console_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void console_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9999CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x99A38; ?write_string@?$console_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_deferred_errno_cache@@@Z; PDB internal.
inline void console_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99A38U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x9C1E8; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_4faf0a58a93e43b3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C1E8U)));
    return target(self);
}

// RVA 0x9C258; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_521a1c40b53dc3ef(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C258U)));
    return target(self);
}

// RVA 0x9C2C8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_d6823719e55b1e8a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C2C8U)));
    return target(self);
}

// RVA 0x9C338; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_eef8586645fac646(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C338U)));
    return target(self);
}

// RVA 0x9C974; ??$write_floating_point@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_a05fd78f6d18b345(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C974U)));
    return target(self, p0);
}

// RVA 0x9C9B4; ??$write_floating_point@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBM@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_31550cb32f5059e9(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C9B4U)));
    return target(self, p0);
}

// RVA 0x9C9F4; ??$write_floating_point@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____wr_986fcdb6edb28b08(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C9F4U)));
    return target(self, p0);
}

// RVA 0x9CA38; ??$write_floating_point@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NAEBN@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_b4481d0b2ba738ac(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA38U)));
    return target(self, p0);
}

// RVA 0x9CB2C; ?get@?$console_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t console_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CB2CU)));
    return target(self);
}

// RVA 0x9CB50; ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t console_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CB50U)));
    return target(self);
}

// RVA 0x9CB78; ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CB78U)));
    return target(self);
}

// RVA 0x9CBB8; ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CBB8U)));
    return target(self);
}

// RVA 0x9CCA8; ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__console_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CCA8U)));
    return target(self);
}

// RVA 0x9CDB4; ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CDB4U)));
    return target(self);
}

// RVA 0x9CEAC; ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_70221c1e317048a6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CEACU)));
    return target(self);
}

// RVA 0x9CFAC; ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_7b15f58341b400ca(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CFACU)));
    return target(self);
}

// RVA 0x9D0AC; ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_7bf048b91fcdd0b6(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D0ACU)));
    return target(self, p0, p1);
}

// RVA 0x9D130; ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_82dc3bb5fc3a49ea(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D130U)));
    return target(self, p0, p1);
}

// RVA 0x9D1B4; ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_293ef41271d9c3a3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D1B4U)));
    return target(self, p0);
}

// RVA 0x9D2E4; ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D2E4U)));
    return target(self);
}

// RVA 0x9D348; ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_9d04d71da3d537d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D348U)));
    return target(self);
}

// RVA 0x9D39C; ?unget@?$console_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void console_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D39CU)));
    target(self, p0);
}

// RVA 0x9D3C0; ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D3C0U)));
    target(self, p0);
}

// RVA 0x9D400; ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D400U)));
    target(self, p0);
}

// RVA 0x9F14C; ??$?RV<lambda_964a5dbffd41b5aa0d45fdb7180ac8f3>@@AEAV<lambda_76b7ce3881063c72d9d9c3f590a24f96>@@V<lambda_c561a53cc468f5ddf59968495e70c67a>@@@?$__crt_seh_guarded_call@H@@QEAAH$$QEAV<lambda_964a5dbffd41b5aa0d45fdb7180ac8f3>@@AEAV<lambda_76b7ce3881063c72d9d9c3f590a24f96>@@$$QEAV<lambda_c561a53cc468f5ddf59968495e70c67a>@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_seh_guarded_call_int__operator___class__lambda_964a5dbffd41b5aa0d45fdb7180a_f003420a834ec59b(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F14CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F2E0; ??$?RV<lambda_0384895ae1aa6ccbfe369a30d6ca2ef7>@@AEAV<lambda_9e0b6ab72a5b3ae37ad997d08b519f50>@@V<lambda_7e22f70504d73c22058e5832bde5914f>@@@?$__crt_seh_guarded_call@G@@QEAAG$$QEAV<lambda_0384895ae1aa6ccbfe369a30d6ca2ef7>@@AEAV<lambda_9e0b6ab72a5b3ae37ad997d08b519f50>@@$$QEAV<lambda_7e22f70504d73c22058e5832bde5914f>@@@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_seh_guarded_call_unsigned_short__operator___class__lambda_0384895ae1aa6ccbf_4b884801021e6964(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F2E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F614; ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_char__set_variable_in_environment_nolock_char____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F614U)));
    return target(p0, p1);
}

// RVA 0x9F624; ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_wchar_t__set_variable_in_environment_nolock_wchar_t____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F624U)));
    return target(p0, p1);
}

// RVA 0xA2A04; ??$?RV<lambda_a22f0c497e5168315e06dae667770027>@@AEAV<lambda_a094494068278ba5130ab06e1292f60a>@@V<lambda_24dc10c13f43218c635520766e23e324>@@@?$__crt_seh_guarded_call@_N@@QEAA_N$$QEAV<lambda_a22f0c497e5168315e06dae667770027>@@AEAV<lambda_a094494068278ba5130ab06e1292f60a>@@$$QEAV<lambda_24dc10c13f43218c635520766e23e324>@@@Z; PDB internal.
[[nodiscard]] inline bool crt_seh_guarded_call_bool__operator___class__lambda_a22f0c497e5168315e06dae6677_b36eb99bc932dff9(void* self, void* p0, void* p1, void* p2) {
    using Fn = bool (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2A04U)));
    return target(self, p0, p1, p2);
}

} // namespace windissect_calls
