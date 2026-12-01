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
if (live_timestamp != 1104239639U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "6ae500081442c38e0cc8d2e3dea30d3ab7971688a60ff5d73daa7f854974804d"; }

// RVA 0x2570; ??$wrapped_invoke@P6APEADHPEBD@ZHPEBDPEAD@__crt_state_management@@YAPEADP6APEADHPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char_const_____int__bc5c249dbebd1ef6(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5280; ?write_character@?$output_adapter_common@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@QEBAX_WQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_wchar_t__class___crt_stdio_output__stream_output_adapter__54a36904e3485fed(const void* self, std::uint16_t p0, const void* p1, void* p2) {
    using Fn = void (*)(const void*, std::uint16_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5280U)));
    target(self, p0, p1, p2);
}

// RVA 0x5490; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_087c288729990ea6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5490U)));
    return target(self);
}

// RVA 0x59C0; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ca3ad9ae01c9db9d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59C0U)));
    return target(self, p0);
}

// RVA 0x5A50; ?write_character_without_count_update@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_N_WAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__write_character_without_count_update(const void* self, std::uint16_t p0, void* p1) {
    using Fn = bool (*)(const void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A50U)));
    return target(self, p0, p1);
}

// RVA 0x5E80; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2041ce06a1e8f3a7(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E80U)));
    return target(self, p0);
}

// RVA 0x5F10; ?unget@?$c_string_character_source@D@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void c_string_character_source_char__unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F10U)));
    target(self, p0);
}

// RVA 0x5F50; ?write_string@?$stream_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void stream_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F50U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x6320; ?validate@?$c_string_character_source@_W@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool c_string_character_source_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6320U)));
    return target(self);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5e8a050a67257cd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_997ee3c54cae200d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6c26224d15aea43b(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_902c673f266d6a1a(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_820a8690eb998d0d(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x6350; ?parse_int_from_format_string@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bf6310fe2b472f14(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6350U)));
    return target(self, p0);
}

// RVA 0x7250; ?unget@?$c_string_character_source@_W@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void c_string_character_source_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7250U)));
    target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____356d7c20675ee691(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____b4fee95e8021acd4(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____6abc83e0ac8471a1(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_51ba1fe712cd59b3(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_b9f44426ba8945e2(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x7D70; ?parse_int_from_format_string@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_76b8c3dd8d755629(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D70U)));
    return target(self, p0);
}

// RVA 0x9370; ?parse_int_from_format_string@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NQEAH@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_a5c6aef4257ee074(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9370U)));
    return target(self, p0);
}

// RVA 0x9D70; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@P6AHXZ@ZPEAU1@P6AHXZH@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@P6AHXZ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t____i_0ce1decb4ca41c3e(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9E60; ??$wrapped_invoke@P6AHPEAUtm@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAUtm@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____int64_t_const__9d28ee73fcf743d6(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9E60; ??$wrapped_invoke@P6AHPEBD0@ZPEBDPEBDH@__crt_state_management@@YAHP6AHPEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____0b945becd401f9fc(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9E60; ??$wrapped_invoke@P6AHPEBE0@ZPEBEPEBEH@__crt_state_management@@YAHP6AHPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_929d4ef0a928c154(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9E60; ??$wrapped_invoke@P6AHPEB_W0@ZPEB_WPEB_WH@__crt_state_management@@YAHP6AHPEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_87efda999b6f9dc0(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F60; ??$wrapped_invoke@P6APEBEPEBE0@ZPEBEPEBEPEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__8cb7bf29fb33e66c(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA250; ??$wrapped_invoke@P6APEADJPEADH@ZJPEADHPEAD@__crt_state_management@@YAPEADP6APEADJPEADH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____long__char____int___long_b1f518005460d706(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA250U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA440; ??$wrapped_invoke@P6AHPEB_W0PEAU__crt_locale_pointers@@@ZPEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_W0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____wchar_t_co_97d40f26a51e0382(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA440U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA4B0; ??$wrapped_invoke@P6ANN@ZNN@__crt_state_management@@YANP6ANN@ZN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double___double__double(void* self, void* p0, double p1) {
    using Fn = double (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4B0U)));
    return target(self, p0, p1);
}

// RVA 0xA540; ??$wrapped_invoke@P6AMM@ZMM@__crt_state_management@@YAMP6AMM@ZM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float___float__float(void* self, void* p0, float p1) {
    using Fn = float (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA540U)));
    return target(self, p0, p1);
}

// RVA 0xA990; ??$wrapped_invoke@P6AHH@ZHH@__crt_state_management@@YAHP6AHH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int___int__int(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA990U)));
    return target(self, p0, p1);
}

// RVA 0xAA20; ??$wrapped_invoke@P6AG_W@Z_WG@__crt_state_management@@YAGP6AG_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t___wchar_t__unsigned_short(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA20U)));
    return target(self, p0, p1);
}

// RVA 0xAAA0; ??$wrapped_invoke@P6AGG@ZGG@__crt_state_management@@YAGP6AGG@ZG@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___936dc5abd550f416(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAA0U)));
    return target(self, p0, p1);
}

// RVA 0xAB90; ??$wrapped_invoke@P6AHG@ZGH@__crt_state_management@@YAHP6AHG@ZG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short___unsigned_short__int(void* self, void* p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB90U)));
    return target(self, p0, p1);
}

// RVA 0xAC80; ??$wrapped_invoke@P6AXPEAX@ZPEAXX@__crt_state_management@@YAXP6AXPEAX@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void_____void____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC80U)));
    target(self, p0, p1);
}

// RVA 0xAD00; ?leave_os_call@__crt_state_management@@YAX_N@Z; PDB internal.
inline void crt_state_management_leave_os_call(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD00U)));
    target(self, p0);
}

// RVA 0xAD30; ?enter_os_call@__crt_state_management@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool crt_state_management_enter_os_call(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD30U)));
    return target(self);
}

// RVA 0xC500; ?internal_get_ptd_head_slow@@YAPEAU__acrt_ptd@@XZ; PDB internal.
[[nodiscard]] inline void* global_internal_get_ptd_head_slow() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC500U)));
    return target();
}

// RVA 0xDB70; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHK@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____559173ff92949640(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDB70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xDF50; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2f0bc66a9a8e1f22(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDF50U)));
    return target(self);
}

// RVA 0xE4C0; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_40606c449e253132(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE4C0U)));
    return target(self);
}

// RVA 0xEB20; ?write_string@?$string_output_adapter@D@__crt_stdio_output@@QEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void string_output_adapter_char__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEB20U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xEED0; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_82c77bb3554aa33c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEED0U)));
    return target(self);
}

// RVA 0xFEC0; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____2fb7b654a96ba899(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFEC0U)));
    return target(self, p0);
}

// RVA 0x10320; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_28359557472bf403(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10320U)));
    return target(self, p0);
}

// RVA 0x107A0; ?validate@?$string_output_adapter@D@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_char__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107A0U)));
    return target(self, p0);
}

// RVA 0x107A0; ?validate@?$string_output_adapter@_W@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool string_output_adapter_wchar_t__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107A0U)));
    return target(self, p0);
}

// RVA 0x108D0; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____f513a7ad9b74fc29(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x108D0U)));
    return target(self, p0);
}

// RVA 0x10D20; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_db50dd33579b2153(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10D20U)));
    return target(self, p0);
}

// RVA 0x111B0; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_28359b57472bfe35(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111B0U)));
    return target(self, p0);
}

// RVA 0x11630; ?validate@?$stream_output_adapter@_W@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_wchar_t__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11630U)));
    return target(self, p0);
}

// RVA 0x11760; ?force_synchronize_per_thread_data@__crt_cached_ptd_host@@AEAAPEAU__acrt_ptd@@XZ; PDB internal.
[[nodiscard]] inline void* crt_cached_ptd_host_force_synchronize_per_thread_data(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11760U)));
    return target(self);
}

// RVA 0x12050; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_44dd916572927cf2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12050U)));
    return target(self);
}

// RVA 0x12B20; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_887f0d3b6abd03eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12B20U)));
    return target(self);
}

// RVA 0x12DB0; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0b71532e965fb6ac(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12DB0U)));
    return target(self);
}

// RVA 0x13560; ?update_locale_slow@__crt_cached_ptd_host@@AEAAXXZ; PDB internal.
inline void crt_cached_ptd_host_update_locale_slow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13560U)));
    target(self);
}

// RVA 0x13630; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c421f36aa4090(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13630U)));
    return target(self);
}

// RVA 0x138E0; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561efee53d8914e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x138E0U)));
    return target(self);
}

// RVA 0x17A30; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_59008f7f82eb5453(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A30U)));
    return target(self, p0);
}

// RVA 0x17EB0; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5900957f82eb5e85(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17EB0U)));
    return target(self, p0);
}

// RVA 0x18330; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_77226249dd034d8f(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18330U)));
    return target(self, p0);
}

// RVA 0x184D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e58a8d883e326d99(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x184D0U)));
    target(self, p0, p1);
}

// RVA 0x184D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_c1d0e6846937354e(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x184D0U)));
    target(self, p0, p1);
}

// RVA 0x184D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_6bcbf0084f8627c7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x184D0U)));
    target(self, p0, p1);
}

// RVA 0x184D0; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fec0e926cd99dcf9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x184D0U)));
    target(self, p0, p1);
}

// RVA 0x188D0; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_59b9f9e9a1307e87(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188D0U)));
    return target(self, p0);
}

// RVA 0x18D24; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaaaa01129b943ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18D24U)));
    return target(self);
}

// RVA 0x190DC; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0469bfa4e74b0728(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x190DCU)));
    return target(self);
}

// RVA 0x193C0; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_34c9550853b7eed1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x193C0U)));
    return target(self);
}

// RVA 0x19560; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed58dfee9e9b2c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19560U)));
    return target(self);
}

// RVA 0x19930; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6adfee9eb9c2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19930U)));
    return target(self);
}

// RVA 0x1A3B0; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3091490f2ac3f1a8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A3B0U)));
    return target(self);
}

// RVA 0x1A870; ?write_string_impl@?$output_adapter_common@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEBAXQEBDHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_char__class___crt_stdio_output__stream_output_adapter_cha_e9787b28d1e43f40(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A870U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x1A960; ?write_character_without_count_update@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NDAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__write_character_without_count_update(const void* self, std::int8_t p0, void* p1) {
    using Fn = bool (*)(const void*, std::int8_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A960U)));
    return target(self, p0, p1);
}

// RVA 0x1A9BC; ?validate@?$stream_output_adapter@D@__crt_stdio_output@@QEBA_NAEAV__crt_cached_ptd_host@@@Z; PDB internal.
[[nodiscard]] inline bool stream_output_adapter_char__validate(const void* self, void* p0) {
    using Fn = bool (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A9BCU)));
    return target(self, p0);
}

// RVA 0x1AB40; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_5d28150cd4b2f0c2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB40U)));
    return target(self);
}

// RVA 0x1B1A0; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_e8a997d8c01190f0(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B1A0U)));
    return target(self);
}

// RVA 0x1CE00; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_008470422e440596(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE00U)));
    return target(self);
}

// RVA 0x1FEA0; ?__acrt_get_utf8_acp_compatibility_codepage@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global___acrt_get_utf8_acp_compatibility_codepage() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FEA0U)));
    return target();
}

// RVA 0x20664; ??$__acrt_convert_wcs_mbs_cp@D_WV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_7c9dea7b4ca7285d2cdb541a38da6275>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_char__wchar_t__class__lambda_7c9dea7b4ca7285d2_1b77172cd6760f0a(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20664U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x20780; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_86d3fe749cc43a3b(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20780U)));
    return target(self, p0);
}

// RVA 0x20780; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_73a00703987b71ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20780U)));
    return target(self, p0);
}

// RVA 0x20780; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_af3a670c1d3ffde5(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20780U)));
    return target(self, p0);
}

// RVA 0x20CDC; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_f788ae46380686e8b737efdd8c720d07>@@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@AEBV<lambda_f788ae46380686e8b737efdd8c720d07>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_f788ae46380686e8b_9746eca8937c869c(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20CDCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x21F74; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F74U)));
    target(self);
}

// RVA 0x21F74; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_internal_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_internal_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F74U)));
    target(self);
}

// RVA 0x244D4; ??$wrapped_invoke@P6AXPEAU__crt_locale_pointers@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__crt_locale_pointers@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___crt_locale_pointe_1a1044c76e9013c4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x244D4U)));
    target(self, p0, p1);
}

// RVA 0x27AF0; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_db50e333579b2b85(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27AF0U)));
    return target(self, p0);
}

// RVA 0x27F70; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____f513a9ad9b74ff8f(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27F70U)));
    return target(self, p0);
}

// RVA 0x283C0; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____2fb7b854a96babff(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x283C0U)));
    return target(self, p0);
}

// RVA 0x29460; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_b6e31e2f400bc97c(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29460U)));
    return target(self);
}

// RVA 0x29A00; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_bb6925da5b25b762(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29A00U)));
    return target(self);
}

// RVA 0x2A140; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_1513c1b0f1094abb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A140U)));
    return target(self);
}

// RVA 0x2ACA4; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@AEBV<lambda_d8593a27d1aa8c02be35c86a17d324c4>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_d8593a27d1aa8c02b_ecc3d84e9cd6828e(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ACA4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2C8C4; ??$__crt_time_is_leap_year@J@@YA_NJ@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_long(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C8C4U)));
    return target(p0);
}

// RVA 0x2DA34; ?__crt_time_is_day_valid@@YA_NHHH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_day_valid(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = bool (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA34U)));
    return target(p0, p1, p2);
}

// RVA 0x2DA90; ??$__crt_time_is_leap_year@H@@YA_NH@Z; PDB internal.
[[nodiscard]] inline bool global___crt_time_is_leap_year_int(std::int32_t p0) {
    using Fn = bool (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA90U)));
    return target(p0);
}

// RVA 0x2FA60; ??$wrapped_invoke@P6APEA_WPEA_WPEB_WPEAPEA_W@ZPEA_WPEB_WPEAPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_WPEAPEA_W@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_578b1e2eb88b0b3e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FA60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x31ED0; ??$__acrt_get_full_path_name_wide@U__crt_win32_buffer_no_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_no_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_wide_struct___crt_win32_buffer_no_resizing(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31ED0U)));
    return target(p0, p1);
}

// RVA 0x31F3C; ??$__acrt_get_full_path_name_wide@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_wide_struct___crt_win32_buffer_public_dynamic_resizing(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31F3CU)));
    return target(p0, p1);
}

// RVA 0x3204C; ?_deallocate@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3204CU)));
    target(self);
}

// RVA 0x3204C; ?_deallocate@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@AEAAXXZ; PDB internal.
inline void crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing___deallocate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3204CU)));
    target(self);
}

// RVA 0x32074; ?detach@?$__crt_win32_buffer@_WU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEA_WXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_wchar_t__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32074U)));
    return target(self);
}

// RVA 0x32898; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_no_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_no_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_no_resizing(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32898U)));
    return target(p0, p1);
}

// RVA 0x32A3C; ??$__acrt_get_full_path_name_narrow_acp_or_utf8@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEBDAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_full_path_name_narrow_acp_or_utf8_struct___crt_win32_buffer_p_be77f5a12256812e(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32A3CU)));
    return target(p0, p1);
}

// RVA 0x32BEC; ?detach@?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* crt_win32_buffer_char__struct___crt_win32_buffer_public_dynamic_resizing__detach(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32BECU)));
    return target(self);
}

// RVA 0x34544; ??$__acrt_convert_wcs_mbs_cp@_WDV<lambda_0952d770c47a5af503e0a56aa8beec95>@@U__crt_win32_buffer_public_dynamic_resizing@@@@YAHQEB_WAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_public_dynamic_resizing@@@@AEBV<lambda_0952d770c47a5af503e0a56aa8beec95>@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_convert_wcs_mbs_cp_wchar_t__char__class__lambda_0952d770c47a5af50_c29e1ef275a33471(const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34544U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x36160; ?process_literal_character_tchar@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_9aa20d520bc1abd6(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36160U)));
    return target(self, p0);
}

// RVA 0x361CC; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_0d5357399ffbe2c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x361CCU)));
    return target(self);
}

// RVA 0x3636C; ?process_conversion_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_70221c1e317048a6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3636CU)));
    return target(self);
}

// RVA 0x3646C; ?process@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__console_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3646CU)));
    return target(self);
}

// RVA 0x3657C; ?process_integer_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_c5e1ceca471a26d7(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3657CU)));
    return target(self, p0, p1);
}

// RVA 0x368C0; ?get@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368C0U)));
    return target(self);
}

// RVA 0x369B8; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_cc615a87eb14904f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x369B8U)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__console_input_adapter_w_af30ec3d1c206b1c(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x3707C; ?validate@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3707CU)));
    return target(self);
}

// RVA 0x370B0; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x370B0U)));
    target(self, p0);
}

// RVA 0x37174; ?process_state@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37174U)));
    return target(self);
}

// RVA 0x37204; ?process_conversion_specifier@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____pro_4a69c6ebf55014f9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37204U)));
    return target(self);
}

// RVA 0x372F0; ?validate_stream_is_ansi_if_required@?$__acrt_stdio_char_traits@D@@SA_NQEAU_iobuf@@@Z; PDB internal.
[[nodiscard]] inline bool acrt_stdio_char_traits_char__validate_stream_is_ansi_if_required(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x372F0U)));
    return target(p0);
}

// RVA 0x374C8; ?process@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x374C8U)));
    return target(self);
}

// RVA 0x376F4; ??$wrapped_invoke@P6AKPEBDPEAPEADH@ZPEBDPEAPEADHK@__crt_state_management@@YAKP6AKPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_a48401d49c718098(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x376F4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x37758; ?set_wide_for_c_s_or_scanset@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37758U)));
    target(self);
}

// RVA 0x37758; ?set_wide_for_c_s_or_scanset@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__set_wide_for_c_s_or_scanset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37758U)));
    target(self);
}

// RVA 0x37880; ?unget@?$string_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void string_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37880U)));
    target(self, p0);
}

// RVA 0x37B88; ??$wrapped_invoke@P6AJPEBD@ZPEBDJ@__crt_state_management@@YAJP6AJPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const_____char_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37B88U)));
    return target(self, p0, p1);
}

// RVA 0x37C50; ??$wrapped_invoke@P6AJPEBDPEAPEADH@ZPEBDPEAPEADHJ@__crt_state_management@@YAJP6AJPEBDPEAPEADH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_d87b25ceddedff10(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C50U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x37F90; ?process@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_char__class___crt_stdio_input__string_input_adapter_char____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F90U)));
    return target(self);
}

// RVA 0x380D0; ?advance@?$format_string_parser@D@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x380D0U)));
    return target(self);
}

// RVA 0x38360; ?scan_optional_field_width@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38360U)));
    return target(self);
}

// RVA 0x38490; ?validate@?$format_string_parser@D@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38490U)));
    return target(self);
}

// RVA 0x384C0; ?scan_optional_length_modifier@?$format_string_parser@D@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_char__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x384C0U)));
    target(self);
}

// RVA 0x38630; ?scan_conversion_specifier@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38630U)));
    return target(self);
}

// RVA 0x38810; ?process_conversion_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_92092cfe3dfacdee(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38810U)));
    return target(self);
}

// RVA 0x389B0; ?process_literal_character@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_747314875fdd4f58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389B0U)));
    return target(self);
}

// RVA 0x39058; ?scan_optional_literal_character_trail_bytes_tchar@?$format_string_parser@D@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_optional_literal_character_trail_bytes_tchar(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39058U)));
    return target(self, p0);
}

// RVA 0x390C0; ?process_integer_specifier@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_5ec64b502d24a65e(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x390C0U)));
    return target(self, p0, p1);
}

// RVA 0x39614; ?process_whitespace@?$input_processor@DV?$stream_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__stream_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39614U)));
    return target(self);
}

// RVA 0x3966C; ?get@?$stream_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t stream_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3966CU)));
    return target(self);
}

// RVA 0x39714; ?unget@?$stream_input_adapter@D@__crt_stdio_input@@QEAAXH@Z; PDB internal.
inline void stream_input_adapter_char__unget(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39714U)));
    target(self, p0);
}

// RVA 0x39740; ?process_whitespace@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39740U)));
    return target(self);
}

// RVA 0x39840; ?get@?$string_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t string_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39840U)));
    return target(self);
}

// RVA 0x3D9D8; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_dee6286b1b5ba92b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D9D8U)));
    return target(self);
}

// RVA 0x3E1E0; ?unget@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E1E0U)));
    target(self, p0);
}

// RVA 0x3E374; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$string_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__string_input_adapter_char____pro_0f1401946dd83bd2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E374U)));
    return target(self);
}

// RVA 0x3E4E0; ?get@?$input_adapter_character_source@V?$string_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E4E0U)));
    return target(self);
}

// RVA 0x3E5F8; ??R<lambda_bdd123a27a08a14f93fbf44b617d0736>@@QEBA@XZ; PDB internal.
inline void lambda_bdd123a27a08a14f93fbf44b617d0736__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E5F8U)));
    target(self);
}

// RVA 0x3E5F8; ??R<lambda_ee7c83d9f0cd4f1299194e0a8d424b67>@@QEBA@XZ; PDB internal.
inline void lambda_ee7c83d9f0cd4f1299194e0a8d424b67__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E5F8U)));
    target(self);
}

// RVA 0x3E898; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f05e955141912945(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E898U)));
    return target(p0);
}

// RVA 0x3E898; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c6b2c9e461534e1c(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E898U)));
    return target(p0);
}

// RVA 0x3E898; ??$is_integral_specifier@_W@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@CA_N_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_b5b20eac7cb59125(std::uint16_t p0) {
    using Fn = bool (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E898U)));
    return target(p0);
}

// RVA 0x3E8D0; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ffcbadf492c440ff(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E8D0U)));
    target(self, p0, p1);
}

// RVA 0x3E8D0; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f5c87c97656afb9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E8D0U)));
    target(self, p0, p1);
}

// RVA 0x3EA1C; ??$type_case_integer@$0BA@@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d1858223451ffc72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA1CU)));
    return target(self, p0);
}

// RVA 0x3EBD4; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_ef18c346eae81993(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBD4U)));
    return target(self, p0);
}

// RVA 0x3EC88; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_fc64fe5f762bb366(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EC88U)));
    return target(self, p0);
}

// RVA 0x3EE48; ?validate_state_for_type_case_a@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_d71a59e52a6c9f24(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE48U)));
    return target(self);
}

// RVA 0x3EED0; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7334bb54ade1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EED0U)));
    return target(self);
}

// RVA 0x3F444; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_9181f072c7739744(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F444U)));
    return target(self, p0);
}

// RVA 0x3F4FC; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_6706265de3cc1e0e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F4FCU)));
    return target(self, p0);
}

// RVA 0x3F5B0; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_1b75783930361320(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F5B0U)));
    return target(self, p0);
}

// RVA 0x3F664; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_bdeae13bfae2411f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F664U)));
    return target(self, p0);
}

// RVA 0x3F71C; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_635429c65ebca2b6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F71CU)));
    return target(self, p0);
}

// RVA 0x3F7D4; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_eeeec77df643473f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F7D4U)));
    target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_5ec764324e1835c0(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f7ed091437fff17(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_264c0eb1b4561402(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_140759a224fbfd83(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_7fb059ec976bba00(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F87C; ?type_case_s_compute_narrow_string_length@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAHH_W@Z; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_5394e7d2e74e2cb3(void* self, std::int32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F87CU)));
    return target(self, p0, p1);
}

// RVA 0x3F940; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2fc41a799cfa4ab2(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F940U)));
    return target(self, p0);
}

// RVA 0x3FB3C; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_822689b7775a163d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB3CU)));
    return target(self);
}

// RVA 0x3FBB0; ??$type_case_integer@$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_d1857c23451ff240(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FBB0U)));
    return target(self, p0);
}

// RVA 0x3FD8C; ?should_format@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1394901b36fc81a9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD8CU)));
    return target(self);
}

// RVA 0x3FD8C; ?should_format@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_c12517ae406a0272(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD8CU)));
    return target(self);
}

// RVA 0x3FD8C; ?should_format@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_5522fcd14a017371(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD8CU)));
    return target(self);
}

// RVA 0x3FD8C; ?should_format@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f8a6d2662a34438(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD8CU)));
    return target(self);
}

// RVA 0x3FD8C; ?should_format@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7cdff3f93ddeee91(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD8CU)));
    return target(self);
}

// RVA 0x3FDAC; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_f49a410a6759f924(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FDACU)));
    return target(self, p0);
}

// RVA 0x3FE64; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_8caefd66e840c1d6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FE64U)));
    return target(self, p0);
}

// RVA 0x3FF1C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_3c7d5f8d2c40b3f7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FF1CU)));
    return target(self, p0);
}

// RVA 0x3FFCC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_4db5fe0effdfdd73(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFCCU)));
    return target(self, p0);
}

// RVA 0x40140; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_be04aa4af4aacb7f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40140U)));
    return target(self, p0);
}

// RVA 0x401F4; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_9c0e9ec03dec0180(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401F4U)));
    return target(self, p0);
}

// RVA 0x402A8; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_48200b89fb9b326e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x402A8U)));
    return target(self, p0);
}

// RVA 0x4035C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_953fcb4f2f453eef(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4035CU)));
    return target(self, p0);
}

// RVA 0x40410; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_08ed68dd67e9a703(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40410U)));
    return target(self, p0);
}

// RVA 0x40760; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_08ed6edd67e9b135(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40760U)));
    return target(self, p0);
}

// RVA 0x40B80; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ffcbabf492c43d99(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B80U)));
    target(self, p0, p1);
}

// RVA 0x40B80; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f5c89c97656b31f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B80U)));
    target(self, p0, p1);
}

// RVA 0x40B80; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_eeeec57df64343d9(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B80U)));
    target(self, p0, p1);
}

// RVA 0x40C30; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6134bb548f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C30U)));
    return target(self);
}

// RVA 0x40EB4; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_397f4db32dd76612(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40EB4U)));
    return target(self, p0);
}

// RVA 0x40FD4; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_af231a0e7e945157(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40FD4U)));
    return target(self, p0);
}

// RVA 0x41088; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_4e19bc6c8f6fdd8f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41088U)));
    return target(self, p0);
}

// RVA 0x4113C; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af070a046cff07a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4113CU)));
    return target(self);
}

// RVA 0x4113C; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795702922fda6a3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4113CU)));
    return target(self);
}

// RVA 0x4121C; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2fc414799cfa4080(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4121CU)));
    return target(self, p0);
}

// RVA 0x41408; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_6f3845d9bc26d8ab(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41408U)));
    return target(self, p0);
}

// RVA 0x414DC; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972d2038ad0a48b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x414DCU)));
    return target(self);
}

// RVA 0x41768; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_7c445fdb82892eb2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41768U)));
    return target(self, p0);
}

// RVA 0x41864; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e4038ad0c321(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41864U)));
    return target(self);
}

// RVA 0x41B88; ?validate_state_for_type_case_a@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_00cfb6c5db7d7a44(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B88U)));
    return target(self);
}

// RVA 0x41C10; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69080d93520e0550(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C10U)));
    return target(self);
}

// RVA 0x41EE8; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795892922fdd11e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41EE8U)));
    return target(self);
}

// RVA 0x4211C; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_57c890001fe6a4bc(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4211CU)));
    target(self, p0, p1);
}

// RVA 0x421D8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____3476a850332b51f7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D8U)));
    target(self, p0, p1);
}

// RVA 0x421D8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_bed321db3a80f665(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D8U)));
    target(self, p0, p1);
}

// RVA 0x421D8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_181f49c3625a867f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D8U)));
    target(self, p0, p1);
}

// RVA 0x421D8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2cd329a412836531(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D8U)));
    target(self, p0, p1);
}

// RVA 0x421D8; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_530ebf321320bd41(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D8U)));
    target(self, p0, p1);
}

// RVA 0x42248; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_67ca4eb2b4ee0475(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42248U)));
    return target(self, p0);
}

// RVA 0x42320; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f2adce0616ab75c3(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42320U)));
    return target(self, p0);
}

// RVA 0x42670; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____ba235cb8dd897f17(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42670U)));
    return target(self, p0);
}

// RVA 0x42750; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2579bd4d19aceba5(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42750U)));
    return target(self, p0);
}

// RVA 0x42A80; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_f2add40616ab7ff5(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42A80U)));
    return target(self, p0);
}

// RVA 0x42DD0; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50759b24a08480ea(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42DD0U)));
    return target(self);
}

// RVA 0x43000; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2579b74d19ace173(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43000U)));
    return target(self, p0);
}

// RVA 0x43450; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9efccd8f316ce(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43450U)));
    return target(self);
}

// RVA 0x43740; ?crop_zeroes@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_crop_zeroes(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43740U)));
    target(self, p0, p1);
}

// RVA 0x437D0; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_92a8f9ce5a3500cf(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x437D0U)));
    return target(self, p0);
}

// RVA 0x438B0; ?type_case_a@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0723046cff321e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x438B0U)));
    return target(self);
}

// RVA 0x43C00; ?force_decimal_point@__crt_stdio_output@@YAXPEADQEAU__crt_locale_pointers@@@Z; PDB internal.
inline void crt_stdio_output_force_decimal_point(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C00U)));
    target(self, p0, p1);
}

// RVA 0x43C70; ?type_case_a@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4eca1430356320(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C70U)));
    return target(self);
}

// RVA 0x43F40; ??$scratch_data@D@formatting_buffer@__crt_stdio_output@@QEAAPEADXZ; PDB internal.
[[nodiscard]] inline void* formatting_buffer_scratch_data_char(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F40U)));
    return target(self);
}

// RVA 0x43FA0; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_59b9f7e9a1307b21(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43FA0U)));
    return target(self, p0);
}

// RVA 0x44170; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_eaa0400a8aab4ea0(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44170U)));
    return target(self, p0);
}

// RVA 0x44320; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_313f7c927559edf6(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44320U)));
    return target(self, p0);
}

// RVA 0x444D0; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_191872a7264e0436(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x444D0U)));
    return target(self, p0);
}

// RVA 0x44690; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____50758e24a0846ad3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c569f17b3003(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed6ddfee9ebedb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f0de53d892e5d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c511f36aa5a0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9eaccd8f30e4f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226b5b7775a6101(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795842922fdc89f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ed91430357c9d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x44690; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_69081c93520e1ecd(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44690U)));
    return target(self);
}

// RVA 0x449A0; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811b18532d87e29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449A0U)));
    return target(self);
}

// RVA 0x44AAC; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a342a6fb83455671(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44AACU)));
    return target(self, p0);
}

// RVA 0x44C60; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a60e5aa3c86508fc(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C60U)));
    target(self, p0, p1);
}

// RVA 0x44D08; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_60c66573a3e7c38c(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D08U)));
    return target(self, p0);
}

// RVA 0x44EAC; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____0f7b69fca9e11a98(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EACU)));
    return target(self, p0);
}

// RVA 0x4504C; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_77226049dd034a29(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4504CU)));
    return target(self, p0);
}

// RVA 0x451FC; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a342a8fb834559d7(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x451FCU)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_c87545a64565735a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f2472d2dd568d797(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_a92156a8661431c2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_b758861c62232ecb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e7ab2abc0e2d1cc6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x453B0; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_ad027c07e9b26696(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453B0U)));
    return target(self, p0);
}

// RVA 0x455B0; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_96238683f8f8888c(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455B0U)));
    return target(self, p0);
}

// RVA 0x455B0; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_1974409e351671eb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455B0U)));
    return target(self, p0);
}

// RVA 0x455B0; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_2420c3ab85e7d2f0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455B0U)));
    return target(self, p0);
}

// RVA 0x455B0; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_78a28e7532c55523(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455B0U)));
    return target(self, p0);
}

// RVA 0x458C0; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_b226aba0a2ecacd9(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458C0U)));
    return target(p0);
}

// RVA 0x458C0; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f90fac910afa29f8(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458C0U)));
    return target(p0);
}

// RVA 0x458C0; ??$is_integral_specifier@D@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@CA_ND@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_035dbbb71c255a81(std::int8_t p0) {
    using Fn = bool (*)(std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458C0U)));
    return target(p0);
}

// RVA 0x458E8; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____5075a924a08498b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458E8U)));
    return target(self);
}

// RVA 0x45C70; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ffed41dfee9e7417(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C70U)));
    return target(self);
}

// RVA 0x45CD8; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____017663cca6c800a7(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45CD8U)));
    return target(self, p0);
}

// RVA 0x45CD8; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1dabd672df0baba9(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45CD8U)));
    return target(self, p0);
}

// RVA 0x45DBC; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af071e046cff299f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45DBCU)));
    return target(self);
}

// RVA 0x45E84; ??$type_case_integer_parse_into_buffer@I$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a60e58a3c8650596(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45E84U)));
    target(self, p0, p1);
}

// RVA 0x45F38; ?type_case_c_tchar@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2ad7e5dcb81993a5(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45F38U)));
    return target(self, p0);
}

// RVA 0x45FE8; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c1d1f36aa01b1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45FE8U)));
    return target(self);
}

// RVA 0x46050; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811858532d83365(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46050U)));
    return target(self);
}

// RVA 0x460B8; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ac8532d875aa(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x460B8U)));
    return target(self);
}

// RVA 0x4645C; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50103813ff7f84eb(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4645CU)));
    return target(self);
}

// RVA 0x46A9C; ?process@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8fdb0249e8bde71d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46A9CU)));
    return target(self);
}

// RVA 0x46E60; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_8c56e1644580b356(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46E60U)));
    return target(self);
}

// RVA 0x46FA8; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_b41abfe5431d03e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46FA8U)));
    return target(self);
}

// RVA 0x47058; ?state_case_type@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b55a752362834e1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47058U)));
    return target(self);
}

// RVA 0x47490; ??$type_case_integer@$09@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2b8117822a111520(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47490U)));
    return target(self, p0);
}

// RVA 0x47670; ??$type_case_integer@$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_2b811d822a111f52(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47670U)));
    return target(self, p0);
}

// RVA 0x47868; ?should_format@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_cb6c5e9e3ec54b61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47868U)));
    return target(self);
}

// RVA 0x47890; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e58a8f883e3270ff(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47890U)));
    target(self, p0, p1);
}

// RVA 0x47890; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_6bcbee084f862461(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47890U)));
    target(self, p0, p1);
}

// RVA 0x47890; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_fec0eb26cd99e05f(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47890U)));
    target(self, p0, p1);
}

// RVA 0x47924; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_490604fce1f3d59f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47924U)));
    return target(self, p0);
}

// RVA 0x479D4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ce8d009fb719e80a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479D4U)));
    return target(self, p0);
}

// RVA 0x479D4; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_66b940953b39c26f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479D4U)));
    return target(self, p0);
}

// RVA 0x47A88; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_262babab585e2491(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47A88U)));
    return target(self, p0);
}

// RVA 0x47A88; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_d76d169883a6b090(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47A88U)));
    return target(self, p0);
}

// RVA 0x47B38; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_a68331a2dc72071b(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47B38U)));
    return target(self, p0);
}

// RVA 0x47B38; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_0498900f28fea0c6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47B38U)));
    return target(self, p0);
}

// RVA 0x47BEC; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_f8daed50695b8c21(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47BECU)));
    return target(self, p0);
}

// RVA 0x47BEC; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_c736f1d3ab1c601e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47BECU)));
    return target(self, p0);
}

// RVA 0x47C9C; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_4dc27fe1eec8f5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47C9CU)));
    return target(self, p0);
}

// RVA 0x47D50; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_1862f827c1f4a0d4(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47D50U)));
    return target(self, p0);
}

// RVA 0x47E6C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_ecc407ff8eda8da7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47E6CU)));
    return target(self, p0);
}

// RVA 0x47FD8; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_156b219ad8a5fdf2(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FD8U)));
    return target(self, p0);
}

// RVA 0x47FD8; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_f6874ad48b91c8ca(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FD8U)));
    return target(self, p0);
}

// RVA 0x48140; ?type_case_a@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104a13ff7fa381(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48140U)));
    return target(self);
}

// RVA 0x4834C; ?validate_state_for_type_case_a@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_be284f01ea2c05b4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4834CU)));
    return target(self);
}

// RVA 0x48458; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_e6168103d53bd488(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48458U)));
    return target(self, p0);
}

// RVA 0x4850C; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50100f13ff7f3f40(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4850CU)));
    return target(self);
}

// RVA 0x48590; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_3fd9ddccd8f2f838(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48590U)));
    return target(self);
}

// RVA 0x48590; ?type_case_s@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_af0731046cff49e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48590U)));
    return target(self);
}

// RVA 0x49750; ??$wrapped_invoke@P6AHPEAU_iobuf@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_____struct__iobuf____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49750U)));
    return target(self, p0, p1);
}

// RVA 0x4ADD0; ?is_os_call@__crt_state_management@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool crt_state_management_is_os_call(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ADD0U)));
    return target(self);
}

// RVA 0x4AE64; ?enter_os_call@__crt_state_management@@YAX_N@Z; PDB internal.
inline void crt_state_management_enter_os_call_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AE64U)));
    target(self, p0);
}

// RVA 0x4AF20; ?leave_os_call@__crt_state_management@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool crt_state_management_leave_os_call_2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF20U)));
    return target(self);
}

// RVA 0x57410; ?write_string@?$string_output_adapter@_W@__crt_stdio_output@@QEBAXQEB_WHQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void string_output_adapter_wchar_t__write_string(const void* self, const void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = void (*)(const void*, const void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57410U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x581D0; ?process@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x581D0U)));
    return target(self);
}

// RVA 0x58440; ?unget@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58440U)));
    target(self, p0);
}

// RVA 0x58480; ?unget@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void stream_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58480U)));
    target(self, p0);
}

// RVA 0x58D98; ?get@?$input_adapter_character_source@V?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__stream_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D98U)));
    return target(self);
}

// RVA 0x58FAC; ?get@?$stream_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t stream_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58FACU)));
    return target(self);
}

// RVA 0x59580; ?scan_scanset_range@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59580U)));
    return target(self);
}

// RVA 0x59760; ?invert@?$scanset_buffer@_W@__crt_stdio_input@@QEAAXXZ; PDB internal.
inline void scanset_buffer_wchar_t__invert(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59760U)));
    target(self);
}

// RVA 0x597EC; ?data@?$scanset_storage@$01@__crt_stdio_input@@QEBAPEAEXZ; PDB internal.
[[nodiscard]] inline void* scanset_storage_2__data(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x597ECU)));
    return target(self);
}

// RVA 0x59838; ?test@?$scanset_buffer@_W@__crt_stdio_input@@QEBA_N_W@Z; PDB internal.
[[nodiscard]] inline bool scanset_buffer_wchar_t__test(const void* self, std::uint16_t p0) {
    using Fn = bool (*)(const void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59838U)));
    return target(self, p0);
}

// RVA 0x59D70; ?validate@?$format_string_parser@_W@__crt_stdio_input@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__validate(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D70U)));
    return target(self);
}

// RVA 0x59DA0; ?process@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59DA0U)));
    return target(self);
}

// RVA 0x59F40; ?advance@?$format_string_parser@_W@__crt_stdio_input@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__advance(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59F40U)));
    return target(self);
}

// RVA 0x5A160; ?scan_conversion_specifier@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_conversion_specifier(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A160U)));
    return target(self);
}

// RVA 0x5A330; ?scan_optional_field_width@?$format_string_parser@_W@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_wchar_t__scan_optional_field_width(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A330U)));
    return target(self);
}

// RVA 0x5A650; ?scan_optional_length_modifier@?$format_string_parser@_W@__crt_stdio_input@@AEAAXXZ; PDB internal.
inline void format_string_parser_wchar_t__scan_optional_length_modifier(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A650U)));
    target(self);
}

// RVA 0x5A800; ?process_conversion_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__0d3ab4738a1ae7da(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A800U)));
    return target(self);
}

// RVA 0x5A980; ?process_integer_specifier@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__a01fda862adde63a(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A980U)));
    return target(self, p0, p1);
}

// RVA 0x5AAD0; ?process_whitespace@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__c360ea376260b4c0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AAD0U)));
    return target(self);
}

// RVA 0x5AB80; ?get@?$string_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t string_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB80U)));
    return target(self);
}

// RVA 0x5B530; ?get@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B530U)));
    return target(self);
}

// RVA 0x5C140; ?unget@?$input_adapter_character_source@V?$string_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__string_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C140U)));
    target(self, p0);
}

// RVA 0x5C184; ?unget@?$string_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void string_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C184U)));
    target(self, p0);
}

// RVA 0x5CFF4; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__aebbca73d5f1919f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CFF4U)));
    return target(self);
}

// RVA 0x5D14C; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$string_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__string_input_adapter_wchar_t__5fb40a5414069656(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D14CU)));
    return target(self);
}

// RVA 0x5D2A8; ??R<lambda_283d5cd4935f5253d095a945c5771a1b>@@QEBA@XZ; PDB internal.
inline void lambda_283d5cd4935f5253d095a945c5771a1b__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D2A8U)));
    target(self);
}

// RVA 0x5D2A8; ??R<lambda_a9f975f7e8316be0241b8392d74a98d8>@@QEBA@XZ; PDB internal.
inline void lambda_a9f975f7e8316be0241b8392d74a98d8__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D2A8U)));
    target(self);
}

// RVA 0x5D2A8; ??R<lambda_ab71cf08e5e7ad30a15505f224e9f7a9>@@QEBA@XZ; PDB internal.
inline void lambda_ab71cf08e5e7ad30a15505f224e9f7a9__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D2A8U)));
    target(self);
}

// RVA 0x5D300; ??$type_case_integer@$0BA@@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_0b6e0e35cc5b8b65(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D300U)));
    return target(self, p0);
}

// RVA 0x5D790; ??$type_case_integer@$09@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_0b6e0835cc5b8133(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D790U)));
    return target(self, p0);
}

// RVA 0x5E410; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_7c6cd05ebd363e32(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E410U)));
    return target(self, p0);
}

// RVA 0x5E8D0; ?enter_os_call_inline@__crt_state_management@@YAX_N@Z; PDB internal.
inline void crt_state_management_enter_os_call_inline(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E8D0U)));
    target(self, p0);
}

// RVA 0x5E910; ??$wrapped_invoke@P6ANNN@ZNNN@__crt_state_management@@YANP6ANNN@ZNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double___double__double__double(void* self, void* p0, double p1, double p2) {
    using Fn = double (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E910U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F3B8; ??$wrapped_invoke@P6AFM@ZMF@__crt_state_management@@YAFP6AFM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float___float__short(void* self, void* p0, float p1) {
    using Fn = std::int16_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F3B8U)));
    return target(self, p0, p1);
}

// RVA 0x5F8C0; ?type_case_s@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4edc14303581b6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F8C0U)));
    return target(self);
}

// RVA 0x602EC; ??$wrapped_invoke@P6AHPEAHIH@ZPEAHIHH@__crt_state_management@@YAHP6AHPEAHIH@Z0IH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____unsigned_int__int____d448ce1c2f5e0a52(void* self, void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x602ECU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x60814; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1@ZPEAPEAU1@PEB_WPEB_WH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__813633e45de44e62(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60814U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63FF0; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7d269f17b461a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63FF0U)));
    return target(self);
}

// RVA 0x643B0; ??$wrapped_invoke@P6APEAPEA_WXZ$$VPEAPEA_W@__crt_state_management@@YAPEAPEA_WP6APEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643B0U)));
    return target(self, p0);
}

// RVA 0x655A0; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_269c341f36aa28c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655A0U)));
    return target(self);
}

// RVA 0x66170; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_88b56241306fff7b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66170U)));
    return target(self);
}

// RVA 0x663B0; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_5795972922fde8e8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663B0U)));
    return target(self);
}

// RVA 0x66708; ??$wrapped_invoke@P6APEA_WKPEA_WH@ZKPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WKPEA_WH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____unsigned_long__wchar__fef02d6cd27d02e2(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66708U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6679C; ??$wrapped_invoke@P6APEA_WJPEA_WH@ZJPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WJPEA_WH@ZJ0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long__wchar_t____int__b2e424dc407c3796(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6679CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66C40; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_4811ba8532d88d74(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66C40U)));
    return target(self);
}

// RVA 0x67080; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd22d16b4f05ecfc(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67080U)));
    return target(self, p0);
}

// RVA 0x673C8; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_776ef893f62a6619(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x673C8U)));
    return target(self, p0);
}

// RVA 0x67580; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_32b370ffe93e9fd1(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67580U)));
    return target(self, p0);
}

// RVA 0x67638; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c8e2f4cb2d0ce2bb(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67638U)));
    return target(self, p0);
}

// RVA 0x676F0; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8cc21b5e658f1f29(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x676F0U)));
    return target(self, p0);
}

// RVA 0x677A4; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613ddd598fb3bc77(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x677A4U)));
    return target(self);
}

// RVA 0x679CC; ??$extract_argument_from_va_list@_K_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_1b0d7b371b0ea572(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679CCU)));
    return target(self, p0);
}

// RVA 0x67A80; ??$type_case_integer@$09@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_1c0e166b4a1f610a(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A80U)));
    return target(self, p0);
}

// RVA 0x67C48; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613def598fb3db0d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C48U)));
    return target(self);
}

// RVA 0x67ED4; ??$extract_argument_from_va_list@PEADPEAD@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_c02b879b152b2045(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67ED4U)));
    return target(self, p0);
}

// RVA 0x67F8C; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_b6c3a175e1b8b5be(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F8CU)));
    return target(self, p0);
}

// RVA 0x6803C; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_6a011c5839b461a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6803CU)));
    return target(self, p0);
}

// RVA 0x681D4; ?validate_state_for_type_case_a@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_42c70f53e391fad7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x681D4U)));
    return target(self);
}

// RVA 0x682F0; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_1565515036ca3226(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x682F0U)));
    return target(self, p0);
}

// RVA 0x68894; ??$wrapped_invoke@P6AFN@ZNF@__crt_state_management@@YAFP6AFN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double___double__short(void* self, void* p0, double p1) {
    using Fn = std::int16_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68894U)));
    return target(self, p0, p1);
}

// RVA 0x68C70; ?process@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_cecfb9e8a9de94bd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C70U)));
    return target(self);
}

// RVA 0x69020; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_35440de4eee23dc6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69020U)));
    return target(self);
}

// RVA 0x69190; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_d73fa147ffabfab8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69190U)));
    return target(self);
}

// RVA 0x69240; ?state_case_type@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e971ddc6bddc833f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69240U)));
    return target(self);
}

// RVA 0x6998C; ?state_case_size@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_e539c9cd94e8787e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6998CU)));
    return target(self);
}

// RVA 0x69A90; ?update_precision@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_2d3a57b00318140c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69A90U)));
    return target(self);
}

// RVA 0x6B790; ?type_case_s@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561f10e53d893376(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B790U)));
    return target(self);
}

// RVA 0x6CEA4; ?type_case_c_tchar@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ff5e31924b3cc582(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CEA4U)));
    return target(self, p0);
}

// RVA 0x6CF8C; ??$extract_argument_from_va_list@GD@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAD@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e3cd0605180e1dbf(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF8CU)));
    return target(self, p0);
}

// RVA 0x6D03C; ??$type_case_integer@$09@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ee211f99276acd72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D03CU)));
    return target(self, p0);
}

// RVA 0x6D1EC; ?type_case_s@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf608150a2e9b5(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1ECU)));
    return target(self);
}

// RVA 0x6D5A4; ?type_case_a@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf4e8150a2cb1f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D5A4U)));
    return target(self);
}

// RVA 0x6D81C; ??$type_case_integer@$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_ee211999276ac340(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D81CU)));
    return target(self, p0);
}

// RVA 0x6D9D0; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_42086a3ec4f992a0(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D9D0U)));
    return target(self, p0);
}

// RVA 0x6D9D0; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_230a7f9691bd1f05(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D9D0U)));
    return target(self, p0);
}

// RVA 0x6DA84; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_f382ea7a7092306f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA84U)));
    return target(self, p0);
}

// RVA 0x6DA84; ??$extract_argument_from_va_list@H_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_d58e3204e18a014a(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA84U)));
    return target(self, p0);
}

// RVA 0x6DB40; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_8de8a277e05c8e03(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DB40U)));
    return target(self, p0);
}

// RVA 0x6DC00; ??$extract_argument_from_va_list@_J_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_72ef08d11b29db2d(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DC00U)));
    return target(self, p0);
}

// RVA 0x6DD70; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_dec5a5fca2b53b48(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DD70U)));
    return target(self, p0);
}

// RVA 0x6DE20; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_8401e81a964fb82b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DE20U)));
    return target(self);
}

// RVA 0x6E360; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_2b006d78952468d1(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E360U)));
    return target(self, p0);
}

// RVA 0x6E6E0; ??$wrapped_invoke@P6AHXZ$$VH@__crt_state_management@@YAHP6AHXZ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void___int(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E6E0U)));
    return target(self, p0);
}

// RVA 0x6E7A0; ?type_case_c_tchar@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____540f3af222e811b4(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E7A0U)));
    return target(self, p0);
}

// RVA 0x6E888; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_5b2f734ac4ff0636(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E888U)));
    return target(self, p0);
}

// RVA 0x6E93C; ?type_case_a@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479968eb52bbde1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E93CU)));
    return target(self);
}

// RVA 0x6EBB4; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a479848eb52b9f4b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EBB4U)));
    return target(self);
}

// RVA 0x6EF70; ??$type_case_integer@$09@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____feb9028519762240(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EF70U)));
    return target(self, p0);
}

// RVA 0x6F148; ??$type_case_integer@$0BA@@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____feb9088519762c72(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F148U)));
    return target(self, p0);
}

// RVA 0x6F320; ??$extract_argument_from_va_list@I_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_7e59f2ac493ceff7(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F320U)));
    return target(self, p0);
}

// RVA 0x6F3D0; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a092e6f88e125fee(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F3D0U)));
    return target(self, p0);
}

// RVA 0x6F484; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_230a4eff9ed83e97(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F484U)));
    return target(self, p0);
}

// RVA 0x6F538; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_099d5e0eadda5dd6(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F538U)));
    return target(self, p0);
}

// RVA 0x6F5E8; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_a6d82d33d76f2ec8(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F5E8U)));
    return target(self, p0);
}

// RVA 0x6F6A0; ??$wrapped_invoke@P6APEAUlconv@@XZ$$VPEAU1@@__crt_state_management@@YAPEAUlconv@@P6APEAU1@XZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_lconv______cdecl____void___struct_lconv(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F6A0U)));
    return target(self, p0);
}

// RVA 0x6FA00; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_792e84b3d28f4a35(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA00U)));
    return target(self, p0);
}

// RVA 0x6FB10; ?type_case_s@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226a0b7775a3d52(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB10U)));
    return target(self);
}

// RVA 0x6FE60; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_4bb90a05a337c5fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FE60U)));
    return target(self);
}

// RVA 0x71180; ??$wrapped_invoke@P6AMMM@ZMMM@__crt_state_management@@YAMP6AMMM@ZMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float___float__float__float(void* self, void* p0, float p1, float p2) {
    using Fn = float (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71200; ??$wrapped_invoke@P6AHHH@ZHHH@__crt_state_management@@YAHP6AHHH@ZHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int___int__int__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71200U)));
    return target(self, p0, p1, p2);
}

// RVA 0x726B4; ??$wrapped_invoke@P6ANNPEAN@ZNPEANN@__crt_state_management@@YANP6ANNPEAN@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_____doubl_a77e7fefb7868666(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x726B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x727D8; ??$wrapped_invoke@P6APEA_WHPEB_W@ZHPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t_const____45129d7224599a62(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x727D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x728E0; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_ba4ec51430355aa1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x728E0U)));
    return target(self);
}

// RVA 0x733C4; ??$wrapped_invoke@P6AMMPEAM@ZMPEAMM@__crt_state_management@@YAMP6AMMPEAM@ZM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_____float__float____float(void* self, void* p0, float p1, void* p2) {
    using Fn = float (*)(void*, void*, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x733C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x73580; ??$wrapped_invoke@P6APEAEPEBE@ZPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_86fe4f5aa543f39e(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73580U)));
    return target(self, p0, p1);
}

// RVA 0x73D98; ??$wrapped_invoke@P6APEAU_iobuf@@I@ZIPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@I@ZI@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____unsigned_int____627b52342a868cbe(void* self, void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73D98U)));
    return target(self, p0, p1);
}

// RVA 0x73EF4; ??$wrapped_invoke@P6AJPEB_W@ZPEB_WJ@__crt_state_management@@YAJP6AJPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const_____wchar_t_const____long(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73EF4U)));
    return target(self, p0, p1);
}

// RVA 0x74334; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WH@ZPEB_WPEAPEA_WHJ@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WH@Z01H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___e1f8225f46045d88(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74334U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x74460; ??$wrapped_invoke@P6AIXZ$$VI@__crt_state_management@@YAIP6AIXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____void___unsigned_int(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74460U)));
    return target(self, p0);
}

// RVA 0x744C0; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_6907e893520dc671(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x744C0U)));
    return target(self);
}

// RVA 0x74920; ??$wrapped_invoke@P6AHPEAH@ZPEAHH@__crt_state_management@@YAHP6AHPEAH@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int_____int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74920U)));
    return target(self, p0, p1);
}

// RVA 0x74920; ??$wrapped_invoke@P6AHPEAU_onexit_table_t@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU_onexit_table_t@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__onexit_table_t______5a0758a4fe544ff0(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74920U)));
    return target(self, p0, p1);
}

// RVA 0x74920; ??$wrapped_invoke@P6AHPEBD@ZPEBDH@__crt_state_management@@YAHP6AHPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const_____char_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74920U)));
    return target(self, p0, p1);
}

// RVA 0x74920; ??$wrapped_invoke@P6AHPEB_W@ZPEB_WH@__crt_state_management@@YAHP6AHPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const_____wchar_t_const____int(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74920U)));
    return target(self, p0, p1);
}

// RVA 0x74EEC; ?type_case_s@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda7c069f17b2784(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74EECU)));
    return target(self);
}

// RVA 0x75690; ??$wrapped_invoke@P6AHPEAI@ZPEAIH@__crt_state_management@@YAHP6AHPEAI@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int_____unsigned_int____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75690U)));
    return target(self, p0, p1);
}

// RVA 0x759E0; ??$wrapped_invoke@P6ANNPEAH@ZNPEAHN@__crt_state_management@@YANP6ANNPEAH@ZN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int_____double__int____double(void* self, void* p0, double p1, void* p2) {
    using Fn = double (*)(void*, void*, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x759E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEADXZ$$VPEAD@__crt_state_management@@YAPEADP6APEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAEXZ$$VPEAE@__crt_state_management@@YAPEAEP6APEAEXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____void___unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAHXZ$$VPEAH@__crt_state_management@@YAPEAHP6APEAHXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_int______cdecl____void___int(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAJXZ$$VPEAJ@__crt_state_management@@YAPEAJP6APEAJXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_long______cdecl____void___long(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAPEADXZ$$VPEAPEAD@__crt_state_management@@YAPEAPEADP6APEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAPEAPEADXZ$$VPEAPEAPEAD@__crt_state_management@@YAPEAPEAPEADP6APEAPEAPEADXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char__________cdecl____void___char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAPEAPEA_WXZ$$VPEAPEAPEA_W@__crt_state_management@@YAPEAPEAPEA_WP6APEAPEAPEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t__________cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEAXXZ$$VPEAX@__crt_state_management@@YAPEAXP6APEAXXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void___void(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEA_WXZ$$VPEA_W@__crt_state_management@@YAPEA_WP6APEA_WXZ@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____void___wchar_t(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x76DE0; ??$wrapped_invoke@P6APEBGXZ$$VPEBG@__crt_state_management@@YAPEBGP6APEBGXZ@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_short_const______cdecl____void___u_e4af1f1e61792688(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DE0U)));
    return target(self, p0);
}

// RVA 0x770D0; ??$wrapped_invoke@P6AHN@ZNH@__crt_state_management@@YAHP6AHN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double___double__int(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770D0U)));
    return target(self, p0, p1);
}

// RVA 0x770D0; ??$wrapped_invoke@P6AJM@ZMJ@__crt_state_management@@YAJP6AJM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____float___float__long(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770D0U)));
    return target(self, p0, p1);
}

// RVA 0x770D0; ??$wrapped_invoke@P6AJN@ZNJ@__crt_state_management@@YAJP6AJN@ZN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____double___double__long(void* self, void* p0, double p1) {
    using Fn = std::int32_t (*)(void*, void*, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770D0U)));
    return target(self, p0, p1);
}

// RVA 0x77120; ??$wrapped_invoke@P6AXPEAU_iobuf@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU_iobuf@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf_____struct__iobuf____void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77120U)));
    target(self, p0, p1);
}

// RVA 0x774D4; ?process_integer_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_82dc3bb5fc3a49ea(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x774D4U)));
    return target(self, p0, p1);
}

// RVA 0x77F84; ?scan_scanset_range@?$format_string_parser@D@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool format_string_parser_char__scan_scanset_range(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F84U)));
    return target(self);
}

// RVA 0x78594; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_3b70d640e193094d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78594U)));
    return target(self);
}

// RVA 0x788C8; ?type_case_Z@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____fda79969f17ae53f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788C8U)));
    return target(self);
}

// RVA 0x788C8; ?type_case_Z@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_561ef9e53d890c61(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788C8U)));
    return target(self);
}

// RVA 0x79038; ??$wrapped_invoke@P6ANPEBDPEAPEAD@ZPEBDPEAPEADN@__crt_state_management@@YANP6ANPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______122d5234119ddeae(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79038U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7929C; ??$wrapped_invoke@P6AHP6AXXZ@ZP6AXXZH@__crt_state_management@@YAHP6AHP6AXXZ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____void____cdecl____void____vo_3e43891549198764(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7929CU)));
    return target(self, p0, p1);
}

// RVA 0x79918; ??$wrapped_invoke@P6AHGG@ZGGH@__crt_state_management@@YAHP6AHGG@ZGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_d152baa10b9e6a8c(void* self, void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79918U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79978; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_87ecb48e9df0acc0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79978U)));
    return target(self);
}

// RVA 0x79978; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_83dd33206d23cfe7(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79978U)));
    return target(self);
}

// RVA 0x79978; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_8f21bccf853e3fc9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79978U)));
    return target(self);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEADPEAD@ZPEADPEAD@__crt_state_management@@YAPEADP6APEADPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_____char____char(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEADPEBD@ZPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char_const_____char_const____char(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEAEPEAE@ZPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAE@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e829c164f36c64ce(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEAUtm@@PEBJ@ZPEBJPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____long_const_____long_ffe75bcfcfd8d776(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEAUtm@@PEB_J@ZPEB_JPEAU1@@__crt_state_management@@YAPEAUtm@@P6APEAU1@PEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct_tm______cdecl____int64_t_const_____i_523f63cadfc880fc(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEA_WPEA_W@ZPEA_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_____wchar_t____wchar_t(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x79E5C; ??$wrapped_invoke@P6APEA_WPEB_W@ZPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t_const_____wch_24911fee2fda37ce(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E5CU)));
    return target(self, p0, p1);
}

// RVA 0x7AA44; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@ZPEAU1@PEAPEAPEADPEAPEAPEADPEAPEAHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEAPEAPEAD1PEAPEAH@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____char_______291e9e982880ff56(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AA44U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x7AF0C; ??$wrapped_invoke@P6APEADPEADPEBDPEAPEAD@ZPEADPEBDPEAPEADPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBDPEAPEAD@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const____ch_a31af320866d5ac0(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7BC54; ??$wrapped_invoke@P6AXPEAU__type_info_node@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__type_info_node@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___type_info_node____39eca0e1551bece4(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BC54U)));
    target(self, p0, p1);
}

// RVA 0x7BDAC; ??$wrapped_invoke@P6ANPEB_W@ZPEB_WN@__crt_state_management@@YANP6ANPEB_W@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const_____wchar_t_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BDACU)));
    return target(self, p0, p1);
}

// RVA 0x7C504; ?assemble_floating_point_infinity@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_infinity(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C504U)));
    target(self, p0, p1);
}

// RVA 0x7C554; ?as_double@floating_point_value@__crt_strtox@@QEBAAEANXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_double(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C554U)));
    return target(self);
}

// RVA 0x7C594; ?as_float@floating_point_value@__crt_strtox@@QEBAAEAMXZ; PDB internal.
[[nodiscard]] inline void* floating_point_value_as_float(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C594U)));
    return target(self);
}

// RVA 0x7CAF8; ??$wrapped_invoke@P6AGGPEAU__crt_locale_pointers@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU__crt_locale_pointers@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___b77ee6d08f146fa4(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CAF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CAF8; ??$wrapped_invoke@P6AGGPEAU_iobuf@@@ZGPEAU1@G@__crt_state_management@@YAGP6AGGPEAU_iobuf@@@ZG0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____unsigned_short___a02ea5cc174259d0(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CAF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CAF8; ??$wrapped_invoke@P6AG_WPEAU_iobuf@@@Z_WPEAU1@G@__crt_state_management@@YAGP6AG_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____wchar_t__struct__cc604eca19ae3586(void* self, void* p0, std::uint16_t p1, void* p2) {
    using Fn = std::uint16_t (*)(void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CAF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CC08; ??$wrapped_invoke@P6AXPEAU__std_exception_data@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__std_exception_data@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_f5d0575b7f37213c(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CC08U)));
    target(self, p0, p1);
}

// RVA 0x7CDE8; ??YDName@@QEAAAEAV0@D@Z; PDB internal.
[[nodiscard]] inline void* DName_operator(void* self, std::int8_t p0) {
    using Fn = void* (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDE8U)));
    return target(self, p0);
}

// RVA 0x7CEF0; ??YDName@@QEAAAEAV0@AEBUStringLiteral@@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_2(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEF0U)));
    return target(self, p0);
}

// RVA 0x7CF74; ??$append@VpcharNode@@@DName@@AEAAXPEBVpcharNode@@@Z; PDB internal.
inline void DName_append_class_pcharNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF74U)));
    target(self, p0);
}

// RVA 0x7D5D0; ??YReplicator@@QEAAAEAV0@AEBVDName@@@Z; PDB internal.
[[nodiscard]] inline void* Replicator_operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D5D0U)));
    return target(self, p0);
}

// RVA 0x7D628; ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* UnDecorator_getUndecoratedName(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D628U)));
    return target(self, p0, p1);
}

// RVA 0x7D874; ?getString@DName@@QEBAPEADPEADH@Z; PDB internal.
[[nodiscard]] inline void* DName_getString(const void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D874U)));
    return target(self, p0, p1);
}

// RVA 0x7E618; ??YDName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_3(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E618U)));
    return target(self, p0);
}

// RVA 0x7E678; ?Destructor@_HeapManager@@QEAAXXZ; PDB internal.
inline void HeapManager_Destructor(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E678U)));
    target(self);
}

// RVA 0x7EB34; ?get_current_character_and_increment_buffer@UnDecorator@@CADXZ; PDB internal.
[[nodiscard]] inline std::int8_t UnDecorator_get_current_character_and_increment_buffer() {
    using Fn = std::int8_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EB34U)));
    return target();
}

// RVA 0x7EE04; ??$doPchar@$00@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_1(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE04U)));
    target(self, p0, p1);
}

// RVA 0x7EEE0; ??$append@VDNameNode@@@DName@@AEAAXPEBVDNameNode@@@Z; PDB internal.
inline void DName_append_class_DNameNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EEE0U)));
    target(self, p0);
}

// RVA 0x7F05C; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_68b8e4371a2109e6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F05CU)));
    return target(self);
}

// RVA 0x7F72C; ??$wrapped_invoke@P6APEADNHPEAD@ZNHPEADPEAD@__crt_state_management@@YAPEADP6APEADNHPEAD@ZNH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__char_____do_878fa319528089d2(void* self, void* p0, double p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F72CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7FA38; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____a7a4ec5ef384d94a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FDA0; ?IsWindowsVersionOrGreater@@YA_NGGG@Z; PDB internal.
[[nodiscard]] inline bool global_IsWindowsVersionOrGreater(std::uint16_t p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = bool (*)(std::uint16_t, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDA0U)));
    return target(p0, p1, p2);
}

// RVA 0x80358; ??$wrapped_invoke@P6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@ZPEAU1@PEAU2@PEBD@__crt_state_management@@YAPEBDP6APEBDPEAU__std_type_info_data@@PEAU__type_info_node@@@Z01@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_char_const______cdecl____struct___std_type__502339b2edd797e0(void* self, const void* p0, void* p1, void* p2) {
    using Fn = const void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80358U)));
    return target(self, p0, p1, p2);
}

// RVA 0x80B94; ?validate_and_update_state_at_end_of_format_string@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_62d89df525504e58(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80B94U)));
    return target(self);
}

// RVA 0x80D44; ??$wrapped_invoke@P6APEAU__crt_locale_pointers@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU__crt_locale_pointers@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct___crt_locale_pointers______cdecl_____fc3f0fd81e8a660a(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80D44U)));
    return target(self, p0, p1, p2);
}

// RVA 0x81454; ??$wrapped_invoke@P6AXPEBU__std_exception_data@@PEAU1@@ZPEBU1@PEAU1@X@__crt_state_management@@YAXP6AXPEBU__std_exception_data@@PEAU1@@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___std_exception_dat_9008b3e27a0b0c9e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81454U)));
    target(self, p0, p1, p2);
}

// RVA 0x814A4; ?type_case_a@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_8226aeb7775a551c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x814A4U)));
    return target(self);
}

// RVA 0x816DC; ??$type_case_integer_parse_into_buffer@I$0BA@@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_c1d0e884693738b4(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x816DCU)));
    target(self, p0, p1);
}

// RVA 0x81824; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____20b67f9e1e5f1068(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81824U)));
    return target(self, p0);
}

// RVA 0x819C4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__console_output_adapter_char____e05e9415a717f7a7(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x819C4U)));
    target(self, p0, p1);
}

// RVA 0x82C7C; ??$wrapped_invoke@P6AXH@ZHX@__crt_state_management@@YAXP6AXH@ZH@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____int___int__void(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82C7CU)));
    target(self, p0, p1);
}

// RVA 0x82C7C; ??$wrapped_invoke@P6AXI@ZIX@__crt_state_management@@YAXP6AXI@ZI@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int___unsigned_int__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82C7CU)));
    target(self, p0, p1);
}

// RVA 0x82DB8; ??$wrapped_invoke@P6ANPEBD@ZPEBDN@__crt_state_management@@YANP6ANPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const_____char_const____double(void* self, const void* p0, const void* p1) {
    using Fn = double (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82DB8U)));
    return target(self, p0, p1);
}

// RVA 0x83FF8; ?GetFileInfoByName@@YA_NQEB_WAEAK11AEA_J222@Z; PDB internal.
[[nodiscard]] inline bool global_GetFileInfoByName(const void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = bool (*)(const void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83FF8U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x84120; ??$wrapped_invoke@P6AMPEB_WPEAPEA_W@ZPEB_WPEAPEA_WM@__crt_state_management@@YAMP6AMPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__fe27042cc13b82f6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84120U)));
    return target(self, p0, p1, p2);
}

// RVA 0x85028; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a5b0ec59ede02e27(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85028U)));
    return target(self);
}

// RVA 0x851DC; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0H@ZPEB_WPEB_WHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___77202ec33d193a82(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851DCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x85A0C; ??$wrapped_invoke@P6AGXZ$$VG@__crt_state_management@@YAGP6AGXZ@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____void___unsigned_short(void* self, void* p0) {
    using Fn = std::uint16_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85A0CU)));
    return target(self, p0);
}

// RVA 0x86940; ??$wrapped_invoke@P6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_430101b5b91898cc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86940U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x869D4; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____40ef75d3596ef4e0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869D4U)));
    return target(self);
}

// RVA 0x86EF4; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____d87e9ec2f8e34f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86EF4U)));
    return target(self);
}

// RVA 0x87254; ?advance_to_next_pass@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_473619050dfd1294(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87254U)));
    return target(self);
}

// RVA 0x872AC; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_dbd260ac6bb0ac2e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x872ACU)));
    return target(self);
}

// RVA 0x873EC; ?write_character@?$output_adapter_common@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@QEBAXDQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_char__class___crt_stdio_output__console_output_adapter_ch_9ec5444a1816dbee(const void* self, std::int8_t p0, const void* p1, void* p2) {
    using Fn = void (*)(const void*, std::int8_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x873ECU)));
    target(self, p0, p1, p2);
}

// RVA 0x87860; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_04c71a8b8e7f89d1(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87860U)));
    return target(self);
}

// RVA 0x87A80; ?getString@pcharNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pcharNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87A80U)));
    return target(self, p0, p1);
}

// RVA 0x87AD8; ??$wrapped_invoke@P6AMPEBDPEAPEAD@ZPEBDPEAPEADM@__crt_state_management@@YAMP6AMPEBDPEAPEAD@Z01@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char________e425da25d0d56082(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = float (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87AD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x87B68; ??$wrapped_invoke@P6ANPEB_WPEAPEA_W@ZPEB_WPEAPEA_WN@__crt_state_management@@YANP6ANPEB_WPEAPEA_W@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____wchar_t_fb07db07a1496e0a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87B68U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88130; ??$wrapped_invoke@P6APEADPEADPEBD@ZPEADPEBDPEAD@__crt_state_management@@YAPEADP6APEADPEADPEBD@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____char_const_____c_cd0432efaad5930c(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88130U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88374; ??$wrapped_invoke@P6AJH@ZHJ@__crt_state_management@@YAJP6AJH@ZH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int___int__long(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88374U)));
    return target(self, p0, p1);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEADPEADPEAU__crt_locale_pointers@@@ZPEADPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____struct___crt_loc_797c94594c9bba16(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEAEPEAEPEAU__crt_locale_pointers@@@ZPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___2db9bd2f6fd02ce2(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEAEPEBE0@ZPEBEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_d26ea6724fd9ab54(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0@ZPEBDPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_3a0e5a7daacd50ec(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0@ZPEB_WPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0@Z00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___0d51df96de3a9298(void* self, const void* p0, const void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88990; ??$wrapped_invoke@P6APEA_WPEA_WPEAU__crt_locale_pointers@@@ZPEA_WPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____struct___c_b67cc1162fcb8e86(void* self, void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88E24; ??$wrapped_invoke@P6APEA_WHPEA_WH@ZHPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WHPEA_WH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int__wchar_t____int___5a7d7027314e0dd2(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E24U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x89784; ??$wrapped_invoke@P6APEADPEADHPEAU_iobuf@@@ZPEADHPEAU1@PEAD@__crt_state_management@@YAPEADP6APEADPEADHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int__struct__iob_39df3e3d2f11be06(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89784U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8C730; ?length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C730U)));
    return target(self);
}

// RVA 0x8CEF4; ??$wrapped_invoke@P6ANJJ@ZJJN@__crt_state_management@@YANP6ANJJ@ZJJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____long__long___long__long__double(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CEF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D374; ??$wrapped_invoke@P6ANNH@ZNHN@__crt_state_management@@YANP6ANNH@ZNH@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__int___double__int__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D374U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D7B8; ??$wrapped_invoke@P6APEA_WPEA_WHPEAU_iobuf@@@ZPEA_WHPEAU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WHPEAU_iobuf@@@Z0H1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int__struc_7ead0999510a5776(void* self, void* p0, void* p1, std::int32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D7B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8DBE4; ??R<lambda_b2e4b863da30a29f1a9fc7ecc6d00735>@@QEBA@XZ; PDB internal.
inline void lambda_b2e4b863da30a29f1a9fc7ecc6d00735__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DBE4U)));
    target(self);
}

// RVA 0x8DBE4; ??R<lambda_c728f12739a3597330a783bb0930d4cc>@@QEBA@XZ; PDB internal.
inline void lambda_c728f12739a3597330a783bb0930d4cc__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DBE4U)));
    target(self);
}

// RVA 0x8DCCC; ?type_case_c_tchar@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_96e343f933b56ff4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DCCCU)));
    return target(self, p0);
}

// RVA 0x8DE28; ??$wrapped_invoke@P6AGH@ZHG@__crt_state_management@@YAGP6AGH@ZH@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____int___int__unsigned_short(void* self, void* p0, std::int32_t p1) {
    using Fn = std::uint16_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DE28U)));
    return target(self, p0, p1);
}

// RVA 0x8E244; ??R<lambda_85175643e3245fab8ee1d5c9ffbed652>@@QEBA@XZ; PDB internal.
inline void lambda_85175643e3245fab8ee1d5c9ffbed652__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E244U)));
    target(self);
}

// RVA 0x8E244; ??R<lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6>@@QEBA@XZ; PDB internal.
inline void lambda_aaca0f6c2c612c0ee38e1ea27fdc2ad6__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E244U)));
    target(self);
}

// RVA 0x915BC; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEA_J@ZPEAU1@PEA_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEA_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t____be2601c0c03b30e0(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x915BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x91860; ?getString@pairNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pairNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91860U)));
    return target(self, p0, p1);
}

// RVA 0x922A0; ??$wrapped_invoke@P6AHPEAJ@ZPEAJH@__crt_state_management@@YAHP6AHPEAJ@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____long_____long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x922A0U)));
    return target(self, p0, p1);
}

// RVA 0x922A0; ??$wrapped_invoke@P6AJPEAU_iobuf@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct__iobuf_____struct__iobuf____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x922A0U)));
    return target(self, p0, p1);
}

// RVA 0x922A0; ??$wrapped_invoke@P6AJPEAUtm@@@ZPEAU1@J@__crt_state_management@@YAJP6AJPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____struct_tm_____struct_tm____long(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x922A0U)));
    return target(self, p0, p1);
}

// RVA 0x922EC; ?process@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_e8faf06e2ea0bb57(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x922ECU)));
    return target(self);
}

// RVA 0x9265C; ?validate_and_update_state_at_beginning_of_format_character@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_0879a33741b1df37(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9265CU)));
    return target(self);
}

// RVA 0x92798; ?advance_to_next_pass@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_e772b947edccd675(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92798U)));
    return target(self);
}

// RVA 0x92798; ?advance_to_next_pass@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_e8b50df1e237e0fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92798U)));
    return target(self);
}

// RVA 0x92B84; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64i32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_c531d82a7bf45026(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92B84U)));
    return target(self, p0, p1, p2);
}

// RVA 0x92BEC; ??$wrapped_invoke@P6AHK@ZKH@__crt_state_management@@YAHP6AHK@ZK@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long___unsigned_long__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92BECU)));
    return target(self, p0, p1);
}

// RVA 0x9318C; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d9efecea65248a6a(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9318CU)));
    return target(self, p0);
}

// RVA 0x93904; ??$set_variable_in_environment_nolock@PEADH@?$__crt_char_traits@D@@SAH$$QEAPEAD$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_char__set_variable_in_environment_nolock_char____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93904U)));
    return target(p0, p1);
}

// RVA 0x93970; ??$wrapped_invoke@P6AHPEAU_iobuf@@JH@ZPEAU1@JHH@__crt_state_management@@YAHP6AHPEAU_iobuf@@JH@Z0JH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____long__int__2f161ce63b5526be(void* self, void* p0, void* p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93970U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x94B94; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_bc880a72a63bb6fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94B94U)));
    return target(self);
}

// RVA 0x973B0; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_3621fc2dce9e476f(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x973B0U)));
    return target(self);
}

// RVA 0x977A0; ?length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977A0U)));
    return target(self);
}

// RVA 0x977A0; ?raw_length@pcharNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pcharNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977A0U)));
    return target(self);
}

// RVA 0x97838; ??$type_case_integer@$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_a9969eb724b0428c(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97838U)));
    return target(self, p0);
}

// RVA 0x9808C; ??$wrapped_invoke@P6AHHPEAU__crt_locale_pointers@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__crt_locale_pointers@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___crt_locale_po_c6b8d7fc0c2ec9fe(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9808CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9808C; ??$wrapped_invoke@P6AHHPEAU_iobuf@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_iobuf@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__iobuf_____int__e40228768163c476(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9808CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9808C; ??$wrapped_invoke@P6AHIPEAU__crt_locale_pointers@@@ZIPEAU1@H@__crt_state_management@@YAHP6AHIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int__struct___crt__1d9c064c4595672c(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9808CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9808C; ??$wrapped_invoke@P6AHKPEAU_EXCEPTION_POINTERS@@@ZKPEAU1@H@__crt_state_management@@YAHP6AHKPEAU_EXCEPTION_POINTERS@@@ZK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long__struct__EXCE_bc3dc5397d1cb66e(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9808CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9808C; ??$wrapped_invoke@P6AIIPEAU__crt_locale_pointers@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU__crt_locale_pointers@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_a1f3c185c51e507a(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9808CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x981F8; ?state_case_size@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_bbb55ef774926500(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x981F8U)));
    return target(self);
}

// RVA 0x98444; ??$set_variable_in_environment_nolock@PEA_WH@?$__crt_char_traits@_W@@SAH$$QEAPEA_W$$QEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_char_traits_wchar_t__set_variable_in_environment_nolock_wchar_t____int(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98444U)));
    return target(p0, p1);
}

// RVA 0x98478; ??$wrapped_invoke@P6AHPEBDH@ZPEBDHH@__crt_state_management@@YAHP6AHPEBDH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int___char_const____int__int(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98478U)));
    return target(self, p0, p1, p2);
}

// RVA 0x98478; ??$wrapped_invoke@P6AHPEB_WH@ZPEB_WHH@__crt_state_management@@YAHP6AHPEB_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int___wcha_43f5acd4e3e11602(void* self, const void* p0, const void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98478U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9855C; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_dfdff51d866f95ae(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9855CU)));
    return target(self, p0);
}

// RVA 0x9855C; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_e22f24802e5e7e4e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9855CU)));
    return target(self, p0);
}

// RVA 0x98E08; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_01bea314ac53a0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98E08U)));
    return target(self);
}

// RVA 0x9A064; ?state_case_size@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_b488612a3c726c5e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A064U)));
    return target(self);
}

// RVA 0x9A320; ?state_case_type@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_d4219b11b60f4721(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A320U)));
    return target(self);
}

// RVA 0x9B1F8; ??$wrapped_invoke@P6AHEHPEAU__crt_locale_pointers@@@ZEHPEAU1@H@__crt_state_management@@YAHP6AHEHPEAU__crt_locale_pointers@@@ZEH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int__struct__ed9cbcfb569735ac(void* self, void* p0, std::uint8_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B1F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9B8EC; ??$wrapped_invoke@P6AMMMM@ZMMMM@__crt_state_management@@YAMP6AMMMM@ZMMM@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__float___flo_e4e10b1fc1ccf61c(void* self, void* p0, float p1, float p2, float p3) {
    using Fn = float (*)(void*, void*, float, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B8ECU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9B97C; ?update_precision@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_eec4c45072d8a103(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B97CU)));
    return target(self);
}

// RVA 0x9BD10; ?length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BD10U)));
    return target(self);
}

// RVA 0x9BD40; ?update_field_width@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_6801cc8718816833(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BD40U)));
    return target(self);
}

// RVA 0x9C240; ?length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C240U)));
    return target(self);
}

// RVA 0x9C240; ?raw_length@charNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t charNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C240U)));
    return target(self);
}

// RVA 0x9C260; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____47c667fb8f67d73a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C260U)));
    return target(self);
}

// RVA 0x9C544; ?update_precision@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_afde21e3b1b8faec(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C544U)));
    return target(self);
}

// RVA 0x9EB70; ?__mblen_utf8@__crt_mbstring@@YAHPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_mbstring___mblen_utf8(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EB70U)));
    return target(self, p0);
}

// RVA 0x9F614; ?process_whitespace@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_9d04d71da3d537d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F614U)));
    return target(self);
}

// RVA 0x9F668; ?get@?$console_input_adapter@_W@__crt_stdio_input@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t console_input_adapter_wchar_t__get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F668U)));
    return target(self);
}

// RVA 0x9F690; ?unget@?$console_input_adapter@_W@__crt_stdio_input@@QEAAXG@Z; PDB internal.
inline void console_input_adapter_wchar_t__unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F690U)));
    target(self, p0);
}

// RVA 0x9F9E4; ?__crt_stdio_path_requires_backslash@@YA_NQEB_W@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F9E4U)));
    return target(p0);
}

// RVA 0x9FD58; ?get@?$console_input_adapter@D@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t console_input_adapter_char__get(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FD58U)));
    return target(self);
}

// RVA 0xA0DD0; ??$type_case_integer@$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_5eb35ec15440d59b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0DD0U)));
    return target(self, p0);
}

// RVA 0xA0F80; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_0c774ad6e4d02478(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0F80U)));
    target(self, p0, p1);
}

// RVA 0xA10AC; ??$wrapped_invoke@P6AHPEAIII@ZPEAIIIH@__crt_state_management@@YAHP6AHPEAIII@Z0II@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int____unsigned_in_6d40731e74c59ab2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA10ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA20A4; ?type_case_Z@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf478150a2bf3a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA20A4U)));
    return target(self);
}

// RVA 0xA21A4; ??R<lambda_1232a416a9149be513dc40db5f8b835d>@@QEBA@XZ; PDB internal.
inline void lambda_1232a416a9149be513dc40db5f8b835d__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21A4U)));
    target(self);
}

// RVA 0xA21A4; ??R<lambda_156378f40168adef48d7ddfcff3a1264>@@QEBA@XZ; PDB internal.
inline void lambda_156378f40168adef48d7ddfcff3a1264__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21A4U)));
    target(self);
}

// RVA 0xA21EC; ??R<lambda_2869a9057330eafa474e853b0696fc23>@@QEBA@XZ; PDB internal.
inline void lambda_2869a9057330eafa474e853b0696fc23__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21ECU)));
    target(self);
}

// RVA 0xA21EC; ??R<lambda_3fab6266ebbbb6a80db50646f7fd7b75>@@QEBA@XZ; PDB internal.
inline void lambda_3fab6266ebbbb6a80db50646f7fd7b75__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21ECU)));
    target(self);
}

// RVA 0xA21EC; ??R<lambda_6c6d19daa7c7d45df7f17119b7c25976>@@QEBA@XZ; PDB internal.
inline void lambda_6c6d19daa7c7d45df7f17119b7c25976__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21ECU)));
    target(self);
}

// RVA 0xA23D0; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_2381f711fcb53f7d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA23D0U)));
    return target(self);
}

// RVA 0xA269C; ??$wrapped_invoke@P6AHHPEAH@ZHPEAHH@__crt_state_management@@YAHP6AHHPEAH@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int_____int__int____int(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA269CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xA26EC; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_63656f8ef4d4873e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA26ECU)));
    return target(self, p0, p1, p2);
}

// RVA 0xA27B0; ??$wrapped_invoke@P6AHPEBDPEAU_iobuf@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__iobuf_7acfac2bb4b045b6(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA27B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2804; ??$wrapped_invoke@P6AHPEBDPEAU_stat64i32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64i32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_398cbbdde29cff88(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2804U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2D18; ??$type_case_integer@$0BA@@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_1c0e106b4a1f56d8(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2D18U)));
    return target(self, p0);
}

// RVA 0xA313C; ?update_field_width@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_c58c939d26027493(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA313CU)));
    return target(self);
}

// RVA 0xA3290; ??$wrapped_invoke@P6AXXZ$$VX@__crt_state_management@@YAXP6AXXZ@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____void___void(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3290U)));
    target(self, p0);
}

// RVA 0xA3670; ?assemble_floating_point_zero@__crt_strtox@@YAX_NAEBVfloating_point_value@1@@Z; PDB internal.
inline void crt_strtox_assemble_floating_point_zero(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3670U)));
    target(self, p0, p1);
}

// RVA 0xA3C28; ?get@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAA_WXZ; PDB internal.
[[nodiscard]] inline std::uint16_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____get(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3C28U)));
    return target(self);
}

// RVA 0xA4150; ?unget@?$input_adapter_character_source@V?$console_input_adapter@_W@__crt_stdio_input@@@__crt_strtox@@QEAAX_W@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_wchar_t____unget(void* self, std::uint16_t p0) {
    using Fn = void (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4150U)));
    target(self, p0);
}

// RVA 0xA4600; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_278258662738dfa6(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4600U)));
    return target(self);
}

// RVA 0xA4A8C; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0PEAU1@@ZPEBDPEBDPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_ff8b54efa0fe5eb2(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4A8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA4B74; ?state_case_type@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_76eaf30fd1e78c59(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4B74U)));
    return target(self);
}

// RVA 0xA57B8; ??$wrapped_invoke@P6ANPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____struct___c_282930957f0ec9f4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA57B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_9204c325d26c6d0b(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c729958bc8b62cbb(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_b2c007f7a2b326ba(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_09340bc9d77e2bbb(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_2add8feff8471df1(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA5DC4; ??$type_case_integer_parse_into_buffer@I$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAAXI_N@Z; PDB internal.
inline void output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_9cd7a8805cfa7381(void* self, std::uint32_t p0, bool p1) {
    using Fn = void (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DC4U)));
    target(self, p0, p1);
}

// RVA 0xA6048; ?type_case_n@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dd2598fb3a9c6(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6048U)));
    return target(self);
}

// RVA 0xA6228; ?type_case_n@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac6c34bb54a1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6228U)));
    return target(self);
}

// RVA 0xA69E0; ??$wrapped_invoke@P6AXPEA_WPEB_W111@ZPEA_WPEB_WPEB_WPEB_WPEB_WX@__crt_state_management@@YAXP6AXPEA_WPEB_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t____wchar_t_const___ff988c892bb6a3f8(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA69E0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xA6B98; ?update_field_width@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_e1bc3df490befa98(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6B98U)));
    return target(self);
}

// RVA 0xA6CD8; ??$wrapped_invoke@P6AHPEAPEA_WPEA_KPEB_W@ZPEAPEA_WPEA_KPEB_WH@__crt_state_management@@YAHP6AHPEAPEA_WPEA_KPEB_W@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t______uint64_t____wc_e7dc9fac4b79180a(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6CD8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA6E2C; ??$extract_argument_from_va_list@F_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_555b0bac0ea3a399(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6E2CU)));
    return target(self, p0);
}

// RVA 0xA6EE4; ??$extract_argument_from_va_list@E_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_9a124e5891f6e65f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6EE4U)));
    return target(self, p0);
}

// RVA 0xA6F98; ??$extract_argument_from_va_list@C_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_2d296d35855ab204(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6F98U)));
    return target(self, p0);
}

// RVA 0xA7050; ??$extract_argument_from_va_list@G_J@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_J@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_f3047e0329c6330f(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7050U)));
    return target(self, p0);
}

// RVA 0xADA28; ??$_CallSETranslator@V__FrameHandler3@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@K1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__CallSETranslator_class___FrameHandler3(void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5, void* p6, std::int32_t p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADA28U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xADA80; ??$_CallSETranslator@V__FrameHandler4@@@@YAHPEAUEHExceptionRecord@@PEA_KPEAU_CONTEXT@@PEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@K1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__CallSETranslator_class___FrameHandler4(void* p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, void* p6, std::int32_t p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADA80U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xADAD8; ?CatchTryBlock@__FrameHandler3@@SAPEBU_s_TryBlockMapEntry@@PEBU_s_FuncInfo@@H@Z; PDB internal.
[[nodiscard]] inline const void* FrameHandler3_CatchTryBlock(const void* p0, std::int32_t p1) {
    using Fn = const void* (*)(const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADAD8U)));
    return target(p0, p1);
}

// RVA 0xADC78; ?ExecutionInCatch@__FrameHandler3@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline bool FrameHandler3_ExecutionInCatch(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADC78U)));
    return target(p0, p1);
}

// RVA 0xADCA8; ?ExecutionInCatch@__FrameHandler4@@SA_NPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z; PDB internal.
[[nodiscard]] inline bool FrameHandler4_ExecutionInCatch(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADCA8U)));
    return target(p0, p1);
}

// RVA 0xADCB4; ?FrameUnwindToEmptyState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToEmptyState(void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADCB4U)));
    target(p0, p1, p2);
}

// RVA 0xADD24; ?FrameUnwindToEmptyState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@@Z; PDB internal.
inline void FrameHandler4_FrameUnwindToEmptyState(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADD24U)));
    target(p0, p1, p2);
}

// RVA 0xADD5C; ?GetEstablisherFrame@__FrameHandler3@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@0@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_GetEstablisherFrame(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADD5CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xADE3C; ?GetEstablisherFrame@__FrameHandler4@@SAPEA_KPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@0@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler4_GetEstablisherFrame(void* p0, void* p1, void* p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADE3CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xAE10C; ?UnwindNestedFrames@__FrameHandler3@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEBU_s_FuncInfo@@HHPEBU_s_HandlerType@@PEAU_xDISPATCHER_CONTEXT@@E@Z; PDB internal.
inline void FrameHandler3_UnwindNestedFrames(void* p0, void* p1, void* p2, void* p3, void* p4, const void* p5, std::int32_t p6, std::int32_t p7, const void* p8, void* p9, std::uint8_t p10) {
    using Fn = void (*)(void*, void*, void*, void*, void*, const void*, std::int32_t, std::int32_t, const void*, void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE10CU)));
    target(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0xAE218; ?UnwindNestedFrames@__FrameHandler4@@SAXPEA_KPEAUEHExceptionRecord@@PEAU_CONTEXT@@0PEAXPEAUFuncInfo4@FH4@@HHPEAUHandlerType4@5@PEAU_xDISPATCHER_CONTEXT@@E@Z; PDB internal.
inline void FrameHandler4_UnwindNestedFrames(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, std::int32_t p6, std::int32_t p7, void* p8, void* p9, std::uint8_t p10) {
    using Fn = void (*)(void*, void*, void*, void*, void*, void*, std::int32_t, std::int32_t, void*, void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE218U)));
    target(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0xAE8C4; ?_CallMemberFunction0@@YAXQEAX0@Z; PDB internal.
inline void global__CallMemberFunction0(const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE8C4U)));
    target(p0, p1);
}

// RVA 0xB01F4; ??$TypeMatchHelper@V__FrameHandler3@@@@YAHPEBU_s_HandlerType@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TypeMatchHelper_class___FrameHandler3(const void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB01F4U)));
    return target(p0, p1, p2);
}

// RVA 0xB0338; ??$TypeMatchHelper@V__FrameHandler4@@@@YAHPEAUHandlerType4@FH4@@PEBU_s_CatchableType@@PEBU_s_ThrowInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TypeMatchHelper_class___FrameHandler4(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0338U)));
    return target(p0, p1, p2);
}

// RVA 0xB0C50; ?CxxCallCatchBlock@__FrameHandler3@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler3_CxxCallCatchBlock(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0C50U)));
    return target(p0);
}

// RVA 0xB0E50; ?CxxCallCatchBlock@__FrameHandler4@@SAPEAXPEAU_EXCEPTION_RECORD@@@Z; PDB internal.
[[nodiscard]] inline void* FrameHandler4_CxxCallCatchBlock(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0E50U)));
    return target(p0);
}

// RVA 0xB10B0; ?DecompHandler@HandlerMap4@FH4@@AEAAXXZ; PDB internal.
inline void HandlerMap4_DecompHandler(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB10B0U)));
    target(self);
}

// RVA 0xB1310; ?FrameUnwindToState@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_FrameUnwindToState(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1310U)));
    target(p0, p1, p2, p3);
}

// RVA 0xB14A0; ?FrameUnwindToState@__FrameHandler4@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEAUFuncInfo4@FH4@@H@Z; PDB internal.
inline void FrameHandler4_FrameUnwindToState(void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB14A0U)));
    target(p0, p1, p2, p3);
}

// RVA 0xB17B0; ?GetHandlerSearchState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetHandlerSearchState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB17B0U)));
    return target(p0, p1, p2);
}

// RVA 0xB19D8; ?ReadEntry@UWMap4@FH4@@AEAAXPEAPEAE@Z; PDB internal.
inline void UWMap4_ReadEntry(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB19D8U)));
    target(self, p0);
}

// RVA 0xB1A7C; ?_CallMemberFunction1@@YAXQEAX00@Z; PDB internal.
inline void global__CallMemberFunction1(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1A7CU)));
    target(p0, p1, p2);
}

// RVA 0xB1A8C; ?_CallMemberFunction2@@YAXQEAX00H@Z; PDB internal.
inline void global__CallMemberFunction2(const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1A8CU)));
    target(p0, p1, p2, p3);
}

// RVA 0xB1AA4; ?getStartStop@UWMap4@FH4@@QEAAXHHAEAViterator@12@0@Z; PDB internal.
inline void UWMap4_getStartStop(void* self, std::int32_t p0, std::int32_t p1, void* p2, void* p3) {
    using Fn = void (*)(void*, std::int32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1AA4U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xB1B78; ?getStateFromIterators@UWMap4@FH4@@SAHAEBViterator@12@H0H0@Z; PDB internal.
[[nodiscard]] inline std::int32_t UWMap4_getStateFromIterators(const void* p0, std::int32_t p1, const void* p2, std::int32_t p3, const void* p4) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1B78U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0xB336C; ?GetCurrentState@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetCurrentState(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB336CU)));
    return target(p0, p1, p2);
}

// RVA 0xB339C; ?GetUnwindTryBlock@__FrameHandler3@@SAHPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_GetUnwindTryBlock(void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB339CU)));
    return target(p0, p1, p2);
}

// RVA 0xB33D4; ?SetState@__FrameHandler3@@SAXPEA_KPEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetState(void* p0, const void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB33D4U)));
    target(p0, p1, p2);
}

// RVA 0xB33E8; ?SetUnwindTryBlock@__FrameHandler3@@SAXPEA_KPEAU_xDISPATCHER_CONTEXT@@PEBU_s_FuncInfo@@H@Z; PDB internal.
inline void FrameHandler3_SetUnwindTryBlock(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB33E8U)));
    target(p0, p1, p2, p3);
}

// RVA 0xB3430; ?StateFromControlPc@__FrameHandler3@@SAHPEBU_s_FuncInfo@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler3_StateFromControlPc(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3430U)));
    return target(p0, p1);
}

// RVA 0xB3440; ?StateFromControlPc@__FrameHandler4@@SAHPEAUFuncInfo4@FH4@@PEAU_xDISPATCHER_CONTEXT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FrameHandler4_StateFromControlPc(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3440U)));
    return target(p0, p1);
}

// RVA 0xB40DC; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB40DCU)));
    target(p0);
}

// RVA 0xB427C; ??$wrapped_invoke@P6AFPEAFPEAN@ZPEAFPEANF@__crt_state_management@@YAFP6AFPEAFPEAN@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____double_____short_2aa431aaaf7bf134(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB427CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB42D0; ??$wrapped_invoke@P6AFPEAFPEAO@ZPEAFPEAOF@__crt_state_management@@YAFP6AFPEAFPEAO@Z01@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____short____long_double______8a9224d6bb7140be(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB42D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4324; ??$wrapped_invoke@P6AFPEAG@ZPEAGF@__crt_state_management@@YAFP6AFPEAG@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____unsigned_short_____unsigned_short____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4324U)));
    return target(self, p0, p1);
}

// RVA 0xB4368; ??$wrapped_invoke@P6AFPEAMF@ZPEAMFF@__crt_state_management@@YAFP6AFPEAMF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____short___float____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4368U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB43BC; ??$wrapped_invoke@P6AFPEAMJ@ZPEAMJF@__crt_state_management@@YAFP6AFPEAMJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____long___float____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB43BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4410; ??$wrapped_invoke@P6AFPEAMMJ@ZPEAMMJF@__crt_state_management@@YAFP6AFPEAMMJ@Z0MJ@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____float____float__long___fl_7342c0e437af443e(void* self, void* p0, void* p1, float p2, std::int32_t p3) {
    using Fn = std::int16_t (*)(void*, void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4410U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4474; ??$wrapped_invoke@P6AFPEAN@ZPEANF@__crt_state_management@@YAFP6AFPEAN@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double_____double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4474U)));
    return target(self, p0, p1);
}

// RVA 0xB4474; ??$wrapped_invoke@P6AFPEAO@ZPEAOF@__crt_state_management@@YAFP6AFPEAO@Z0@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double_____long_double____short(void* self, void* p0, void* p1) {
    using Fn = std::int16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4474U)));
    return target(self, p0, p1);
}

// RVA 0xB44B8; ??$wrapped_invoke@P6AFPEANF@ZPEANFF@__crt_state_management@@YAFP6AFPEANF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____short___double____short__short(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB44B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB450C; ??$wrapped_invoke@P6AFPEANJ@ZPEANJF@__crt_state_management@@YAFP6AFPEANJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____double____long___double____long__short(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB450CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4560; ??$wrapped_invoke@P6AFPEAOF@ZPEAOFF@__crt_state_management@@YAFP6AFPEAOF@Z0F@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____short___lo_8cc333dbbba3f0e2(void* self, void* p0, void* p1, std::int16_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4560U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB45B4; ??$wrapped_invoke@P6AFPEAOJ@ZPEAOJF@__crt_state_management@@YAFP6AFPEAOJ@Z0J@Z; PDB internal.
[[nodiscard]] inline std::int16_t crt_state_management_wrapped_invoke_short____cdecl____long_double____long___lon_7117f3a4fdf4b188(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int16_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB45B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB466C; ??$wrapped_invoke@P6AGPEAU_iobuf@@@ZPEAU1@G@__crt_state_management@@YAGP6AGPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint16_t crt_state_management_wrapped_invoke_unsigned_short____cdecl____struct__iobuf____070d8663327c7a1c(void* self, void* p0, void* p1) {
    using Fn = std::uint16_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB466CU)));
    return target(self, p0, p1);
}

// RVA 0xB46BC; ??$wrapped_invoke@P6AHEH@ZEHH@__crt_state_management@@YAHP6AHEH@ZEH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char__int___unsigned_char__int__int(void* self, void* p0, std::uint8_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint8_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB46BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB470C; ??$wrapped_invoke@P6AHGGPEAU__crt_locale_pointers@@@ZGGPEAU1@H@__crt_state_management@@YAHP6AHGGPEAU__crt_locale_pointers@@@ZGG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_short__unsigned_sh_62cab274f08b0b72(void* self, void* p0, std::uint16_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB470CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4774; ??$wrapped_invoke@P6AHHHJ@ZHHJH@__crt_state_management@@YAHP6AHHHJ@ZHHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__long___int__int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4774U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB47D8; ??$wrapped_invoke@P6AHHHPEAU__crt_locale_pointers@@@ZHHPEAU1@H@__crt_state_management@@YAHP6AHHHPEAU__crt_locale_pointers@@@ZHH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__int__struct___crt_loca_6e152e8e4f1931be(void* self, void* p0, std::int32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB47D8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB483C; ??$wrapped_invoke@P6AHHJ@ZHJH@__crt_state_management@@YAHP6AHHJ@ZHJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__long___int__long__int(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB483CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB488C; ??$wrapped_invoke@P6AHHPEAU__utimbuf32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf32_____574cf147da6b24ca(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB488CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB48DC; ??$wrapped_invoke@P6AHHPEAU__utimbuf64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU__utimbuf64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct___utimbuf64_____71cbcdf6eb84a940(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB48DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB492C; ??$wrapped_invoke@P6AHHPEAU_stat32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32____int__663c143a51716664(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB492CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB497C; ??$wrapped_invoke@P6AHHPEAU_stat32i64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat32i64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat32i64____i_57daf34415dbc76e(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB497CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB49CC; ??$wrapped_invoke@P6AHHPEAU_stat64@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64____int__54eb5fafdee517a6(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB49CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4A1C; ??$wrapped_invoke@P6AHHPEAU_stat64i32@@@ZHPEAU1@H@__crt_state_management@@YAHP6AHHPEAU_stat64i32@@@ZH0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__struct__stat64i32____i_ae428b68deb84c52(void* self, void* p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4A1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4A6C; ??$wrapped_invoke@P6AHHPEAXI@ZHPEAXIH@__crt_state_management@@YAHP6AHHPEAXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void____unsigned_int___21c6cf929159002a(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4A6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4AD0; ??$wrapped_invoke@P6AHHPEBXI@ZHPEBXIH@__crt_state_management@@YAHP6AHHPEBXI@ZH0I@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int__void_const____unsigned_2fc1137e06e4ed46(void* self, const void* p0, std::int32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::int32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4AD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4B84; ??$wrapped_invoke@P6AHI@ZIH@__crt_state_management@@YAHP6AHI@ZI@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_int___unsigned_int__int(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4B84U)));
    return target(self, p0, p1);
}

// RVA 0xB4B84; ??$wrapped_invoke@P6AII@ZII@__crt_state_management@@YAIP6AII@ZI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int___uns_2e735cf52e56c274(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4B84U)));
    return target(self, p0, p1);
}

// RVA 0xB4BD0; ??$wrapped_invoke@P6AHM@ZMH@__crt_state_management@@YAHP6AHM@ZM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float___float__int(void* self, void* p0, float p1) {
    using Fn = std::int32_t (*)(void*, void*, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4BD0U)));
    return target(self, p0, p1);
}

// RVA 0xB4C1C; ??$wrapped_invoke@P6AHMM@ZMMH@__crt_state_management@@YAHP6AHMM@ZMM@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____float__float___float__float__int(void* self, void* p0, float p1, float p2) {
    using Fn = std::int32_t (*)(void*, void*, float, float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4C1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4C78; ??$wrapped_invoke@P6AHNN@ZNNH@__crt_state_management@@YAHP6AHNN@ZNN@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____double__double___double__double__int(void* self, void* p0, double p1, double p2) {
    using Fn = std::int32_t (*)(void*, void*, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4C78U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB4DE4; ??$wrapped_invoke@P6AHPEBD0PEAU__crt_locale_pointers@@@ZPEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBD0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____char_const____c5a11250522a087a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4DE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4DE4; ??$wrapped_invoke@P6AHPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@H@__crt_state_management@@YAHP6AHPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_char_const____unsi_f1da65fef877878a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4DE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB5060; ??$wrapped_invoke@P6AHPEAD_W@ZPEAD_WH@__crt_state_management@@YAHP6AHPEAD_W@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t___char____wchar_t__int(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5060U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB50B4; ??$wrapped_invoke@P6AHPEAD_WPEAU__crt_locale_pointers@@@ZPEAD_WPEAU1@H@__crt_state_management@@YAHP6AHPEAD_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char____wchar_t__struct___c_e452dcd9e43a80be(void* self, void* p0, void* p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB50B4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB54A0; ??$wrapped_invoke@P6AHPEAHPEBDHHH@ZPEAHPEBDHHHH@__crt_state_management@@YAHP6AHPEAHPEBDHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____char_const____int__i_f3b1cd23537bb1a0(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB54A0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB5510; ??$wrapped_invoke@P6AHPEAHPEB_WHHH@ZPEAHPEB_WHHHH@__crt_state_management@@YAHP6AHPEAHPEB_WHHH@Z01HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____int____wchar_t_const____int_7f440f0eb6a9deb2(void* self, const void* p0, void* p1, const void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5510U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB5580; ??$wrapped_invoke@P6AHPEAK@ZPEAKH@__crt_state_management@@YAHP6AHPEAK@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____unsigned_long_____unsigned_long____int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5580U)));
    return target(self, p0, p1);
}

// RVA 0xB55C4; ??$wrapped_invoke@P6AHPEAPEAD@ZPEAPEADH@__crt_state_management@@YAHP6AHPEAPEAD@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_______char______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB55C4U)));
    return target(self, p0, p1);
}

// RVA 0xB5608; ??$wrapped_invoke@P6AHPEAPEADPEA_KPEBD@ZPEAPEADPEA_KPEBDH@__crt_state_management@@YAHP6AHPEAPEADPEA_KPEBD@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char______uint64_t____char__a55dd048acbbabbe(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5608U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB566C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@@ZPEAPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf_______struct__iobuf______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB566CU)));
    return target(self, p0, p1);
}

// RVA 0xB56B0; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1@ZPEAPEAU1@PEBDPEBDH@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1@Z011@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_07cd882a7b4a31a6(void* self, const void* p0, void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB56B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB5714; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEBD1PEAU1@@ZPEAPEAU1@PEBDPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEBD1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______char_con_a2ef19b9caf06a60(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5714U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB577C; ??$wrapped_invoke@P6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@ZPEAPEAU1@PEB_WPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEAPEAU_iobuf@@PEB_W1PEAU1@@Z0112@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf______wchar_t__8afdda2b32e7df4c(void* self, const void* p0, void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB577CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB57E4; ??$wrapped_invoke@P6AHPEAPEA_W@ZPEAPEA_WH@__crt_state_management@@YAHP6AHPEAPEA_W@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_______wchar_t______int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB57E4U)));
    return target(self, p0, p1);
}

// RVA 0xB5944; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEAD@ZPEAU1@PEADH@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEAD@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____a232c078705428ba(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5944U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB5998; ??$wrapped_invoke@P6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@ZPEAU1@PEADPEAU2@H@__crt_state_management@@YAHP6AHPEAU_LDOUBLE@@PEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__LDOUBLE____char_____afe9a91df09da1c2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5998U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB59FC; ??$wrapped_invoke@P6AHPEAU__timeb32@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb32@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb32____struct___timeb32___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB59FCU)));
    return target(self, p0, p1);
}

// RVA 0xB5A40; ??$wrapped_invoke@P6AHPEAU__timeb64@@@ZPEAU1@H@__crt_state_management@@YAHP6AHPEAU__timeb64@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct___timeb64____struct___timeb64___int(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5A40U)));
    return target(self, p0, p1);
}

// RVA 0xB5AEC; ??$wrapped_invoke@P6AHPEAU_iobuf@@PEB_J@ZPEAU1@PEB_JH@__crt_state_management@@YAHP6AHPEAU_iobuf@@PEB_J@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__iobuf____int64_t_co_a0d49d24d3c0c7dc(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5AECU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB5B40; ??$wrapped_invoke@P6AHPEAU_timespec32@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec32@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec32___int____ac6f9188202d0ae8(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5B40U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB5B90; ??$wrapped_invoke@P6AHPEAU_timespec64@@H@ZPEAU1@HH@__crt_state_management@@YAHP6AHPEAU_timespec64@@H@Z0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct__timespec64___int____b583d1659374e44a(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5B90U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB5BE0; ??$wrapped_invoke@P6AHPEAUtm@@PEBJ@ZPEAU1@PEBJH@__crt_state_management@@YAHP6AHPEAUtm@@PEBJ@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____struct_tm____long_const_____bfc69f86d75694fe(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5BE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB61A8; ??$wrapped_invoke@P6AHPEBDHHH@ZPEBDHHHH@__crt_state_management@@YAHP6AHPEBDHHH@Z0HHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_1aa7c58341b07186(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB61A8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB6210; ??$wrapped_invoke@P6AHPEBDHHHPEAHH@ZPEBDHHHPEAHHH@__crt_state_management@@YAHP6AHPEBDHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____int__int__int_809c0a334e9a077e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6210U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xB6288; ??$wrapped_invoke@P6AHPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___crt__9fef12cbe5714566(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6288U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6288; ??$wrapped_invoke@P6AJPEBDPEAU__crt_locale_pointers@@@ZPEBDPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____struct___crt_ac7e4d4a72926908(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6288U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB62DC; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_1b69addf0cce42ce(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB62DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6330; ??$wrapped_invoke@P6AHPEBDPEAU__utimbuf64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU__utimbuf64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct___utim_80e548239af819fa(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6330U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6384; ??$wrapped_invoke@P6AHPEBDPEAU_stat32@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_57861cbb260bfe5e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6384U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB63D8; ??$wrapped_invoke@P6AHPEBDPEAU_stat32i64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat3_826d9a56b68a3658(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB63D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB642C; ??$wrapped_invoke@P6AHPEBDPEAU_stat64@@@ZPEBDPEAU1@H@__crt_state_management@@YAHP6AHPEBDPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____char_const____struct__stat6_3495a0a54b33e296(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB642CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB666C; ??$wrapped_invoke@P6AHPEB_WHHHPEAHH@ZPEB_WHHHPEAHHH@__crt_state_management@@YAHP6AHPEB_WHHHPEAHH@Z0HHH1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____int__int___18ccb4c315d9bb3e(void* self, const void* p0, const void* p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, void* p5, std::int32_t p6) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, std::int32_t, std::int32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB666CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xB66E4; ??$wrapped_invoke@P6AHPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___c_30c2c9d32be2ce6e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB66E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB66E4; ??$wrapped_invoke@P6AJPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____struct____321c4379d4a55028(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB66E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6738; ??$wrapped_invoke@P6AHPEB_WPEAU__utimbuf32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU__utimbuf32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct___u_7e5ef3b28a7af128(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6738U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB678C; ??$wrapped_invoke@P6AHPEB_WPEAU_iobuf@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_iobuf@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__io_5d4a88c927b246b0(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB678CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB67E0; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e5c37371904aef42(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB67E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6834; ??$wrapped_invoke@P6AHPEB_WPEAU_stat32i64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat32i64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_d781343666e1426a(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6834U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6888; ??$wrapped_invoke@P6AHPEB_WPEAU_stat64@@@ZPEB_WPEAU1@H@__crt_state_management@@YAHP6AHPEB_WPEAU_stat64@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_int____cdecl____wchar_t_const____struct__st_e9512720989b838c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6888U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6B6C; ??$wrapped_invoke@P6AIII@ZIII@__crt_state_management@@YAIP6AIII@ZII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__unsi_d9fd605249310252(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6B6CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6BBC; ??$wrapped_invoke@P6AIIPEAU_diskfree_t@@@ZIPEAU1@I@__crt_state_management@@YAIP6AIIPEAU_diskfree_t@@@ZI0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_int__stru_2f43d34326771342(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6BBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6C0C; ??$wrapped_invoke@P6AIPEAUtm@@@ZPEAU1@I@__crt_state_management@@YAIP6AIPEAUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm_____stru_53adc8ded0675c0c(void* self, void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6C0CU)));
    return target(self, p0, p1);
}

// RVA 0xB6C50; ??$wrapped_invoke@P6AIPEAUtm@@I@ZPEAU1@II@__crt_state_management@@YAIP6AIPEAUtm@@I@Z0I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____struct_tm____unsig_103e4c1ed554ce34(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6C50U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6CA0; ??$wrapped_invoke@P6AIPEBE@ZPEBEI@__crt_state_management@@YAIP6AIPEBE@Z0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_722f235d7b2fef74(void* self, const void* p0, const void* p1) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6CA0U)));
    return target(self, p0, p1);
}

// RVA 0xB6CE4; ??$wrapped_invoke@P6AIPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@I@__crt_state_management@@YAIP6AIPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_int____cdecl____unsigned_char_cons_cc13c53c7950a4c4(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6CE4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6D38; ??$wrapped_invoke@P6AJHJH@ZHJHJ@__crt_state_management@@YAJP6AJHJH@ZHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____int__long__int___int__long__int__long(void* self, void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6D38U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB6D9C; ??$wrapped_invoke@P6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@J@__crt_state_management@@YAJP6AJPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____char_const____char______in_29d293283263c158(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6D9CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB6E04; ??$wrapped_invoke@P6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@J@__crt_state_management@@YAJP6AJPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::int32_t crt_state_management_wrapped_invoke_long____cdecl____wchar_t_const____wchar_t___7998b8a05db560b4(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6E04U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB6E6C; ??$wrapped_invoke@P6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@ZPEBDPEAPEADHPEAU1@K@__crt_state_management@@YAKP6AKPEBDPEAPEADHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____char_const____cha_5f56c1875ba63650(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6E6CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB6ED4; ??$wrapped_invoke@P6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WHPEAU1@K@__crt_state_management@@YAKP6AKPEB_WPEAPEA_WHPEAU__crt_locale_pointers@@@Z01H2@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____wchar_t_const_____ccda0e2ce549ef5c(void* self, const void* p0, const void* p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::uint32_t (*)(void*, const void*, const void*, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6ED4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB6F3C; ??$wrapped_invoke@P6AKXZ$$VK@__crt_state_management@@YAKP6AKXZ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t crt_state_management_wrapped_invoke_unsigned_long____cdecl____void___unsigned_long(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6F3CU)));
    return target(self, p0);
}

// RVA 0xB6F78; ??$wrapped_invoke@P6AMMH@ZMHM@__crt_state_management@@YAMP6AMMH@ZMH@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__int___float__int__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6F78U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6F78; ??$wrapped_invoke@P6AMMJ@ZMJM@__crt_state_management@@YAMP6AMMJ@ZMJ@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__long___float__long__float(void* self, void* p0, float p1, std::int32_t p2) {
    using Fn = float (*)(void*, void*, float, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6F78U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6F78; ??$wrapped_invoke@P6ANNJ@ZNJN@__crt_state_management@@YANP6ANNJ@ZNJ@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__long___double__long__double(void* self, void* p0, double p1, std::int32_t p2) {
    using Fn = double (*)(void*, void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6F78U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6FD8; ??$wrapped_invoke@P6AMMI@ZMIM@__crt_state_management@@YAMP6AMMI@ZMI@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__unsigned_int___flo_4c5fa98b218c6e10(void* self, void* p0, float p1, std::uint32_t p2) {
    using Fn = float (*)(void*, void*, float, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6FD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB702C; ??$wrapped_invoke@P6AMMMPEAH@ZMMPEAHM@__crt_state_management@@YAMP6AMMMPEAH@ZMM0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float__int_____flo_b89bca17a0b567bc(void* self, void* p0, float p1, float p2, void* p3) {
    using Fn = float (*)(void*, void*, float, float, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB702CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB70E4; ??$wrapped_invoke@P6AMMPEBMH@ZMPEBMHM@__crt_state_management@@YAMP6AMMPEBMH@ZM0H@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____float__float_const____int_41d7536632f3ed98(void* self, const void* p0, float p1, const void* p2, std::int32_t p3) {
    using Fn = float (*)(void*, const void*, float, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB70E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7148; ??$wrapped_invoke@P6AMPEBD@ZPEBDM@__crt_state_management@@YAMP6AMPEBD@Z0@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const_____char_const____float(void* self, const void* p0, const void* p1) {
    using Fn = float (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7148U)));
    return target(self, p0, p1);
}

// RVA 0xB7198; ??$wrapped_invoke@P6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@M@__crt_state_management@@YAMP6AMPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____char_const____char______s_edf19ba0e09a0090(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7198U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7208; ??$wrapped_invoke@P6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@ZPEB_WPEAPEA_WPEAU1@M@__crt_state_management@@YAMP6AMPEB_WPEAPEA_WPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline float crt_state_management_wrapped_invoke_float____cdecl____wchar_t_const____wchar_t__7479ef01eb5f9be8(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = float (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7208U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB72E8; ??$wrapped_invoke@P6ANHN@ZHNN@__crt_state_management@@YANP6ANHN@ZHN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____int__double___int__double__double(void* self, void* p0, std::int32_t p1, double p2) {
    using Fn = double (*)(void*, void*, std::int32_t, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB72E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7344; ??$wrapped_invoke@P6ANNI@ZNIN@__crt_state_management@@YANP6ANNI@ZNI@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__unsigned_int___d_046962af0be67fda(void* self, void* p0, double p1, std::uint32_t p2) {
    using Fn = double (*)(void*, void*, double, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7344U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7398; ??$wrapped_invoke@P6ANNNN@ZNNNN@__crt_state_management@@YANP6ANNNN@ZNNN@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__double___fb73f6fb7f1ae65c(void* self, void* p0, double p1, double p2, double p3) {
    using Fn = double (*)(void*, void*, double, double, double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7398U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7400; ??$wrapped_invoke@P6ANNNPEAH@ZNNPEAHN@__crt_state_management@@YANP6ANNNPEAH@ZNN0@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double__int______9fcc8dca534a16d8(void* self, void* p0, double p1, double p2, void* p3) {
    using Fn = double (*)(void*, void*, double, double, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7400U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB74B8; ??$wrapped_invoke@P6ANNPEBNH@ZNPEBNHN@__crt_state_management@@YANP6ANNPEBNH@ZN0H@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____double__double_const_____9b12a808b2dfdb04(void* self, const void* p0, double p1, const void* p2, std::int32_t p3) {
    using Fn = double (*)(void*, const void*, double, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB74B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB751C; ??$wrapped_invoke@P6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@ZPEBDPEAPEADPEAU1@N@__crt_state_management@@YANP6ANPEBDPEAPEADPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____char_const____char_______7ad27090e80649dc(void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = double (*)(void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB751CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB758C; ??$wrapped_invoke@P6ANPEB_WPEAU__crt_locale_pointers@@@ZPEB_WPEAU1@N@__crt_state_management@@YANP6ANPEB_WPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline double crt_state_management_wrapped_invoke_double____cdecl____wchar_t_const____struct__1be2522feea4390c(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = double (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB758CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7950; ??$wrapped_invoke@P6APEADH@ZHPEAD@__crt_state_management@@YAPEADP6APEADH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int___int__char(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7950U)));
    return target(self, p0, p1);
}

// RVA 0xB7994; ??$wrapped_invoke@P6APEADHPEADH@ZHPEADHPEAD@__crt_state_management@@YAPEADP6APEADHPEADH@ZH0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____int__char____int___int__char____int__char(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7994U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7A04; ??$wrapped_invoke@P6APEADKPEADH@ZKPEADHPEAD@__crt_state_management@@YAPEADP6APEADKPEADH@ZK0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____unsigned_long__char____i_9616579bfb853e0e(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7A04U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7A68; ??$wrapped_invoke@P6APEADNHPEAH0@ZNHPEAHPEAHPEAD@__crt_state_management@@YAPEADP6APEADNHPEAH0@ZNH00@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____double__int__int____int__b7e28ca86023fdca(void* self, void* p0, double p1, std::int32_t p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, void*, double, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7A68U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB7AE0; ??$wrapped_invoke@P6APEADPEADH@ZPEADHPEAD@__crt_state_management@@YAPEADP6APEADPEADH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____char____int___char____int__char(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7AE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7BEC; ??$wrapped_invoke@P6APEADPEBUtm@@@ZPEBU1@PEAD@__crt_state_management@@YAPEADP6APEADPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_char______cdecl____struct_tm_const_____stru_6d1e5f834d77a972(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7BECU)));
    return target(self, p0, p1);
}

// RVA 0xB7CF8; ??$wrapped_invoke@P6APEAEPEAEI@ZPEAEIPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEI@Z0I@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___6bc4161cc848f2fe(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7CF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7D4C; ??$wrapped_invoke@P6APEAEPEAEIPEAU__crt_locale_pointers@@@ZPEAEIPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___e7cfa8e3dcce809e(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void* (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7D4CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7DB0; ??$wrapped_invoke@P6APEBEPEBEIPEAU__crt_locale_pointers@@@ZPEBEIPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBEIPEAU__crt_locale_pointers@@@Z0I1@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__7aad2d87d64170a6(void* self, const void* p0, const void* p1, std::uint32_t p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7DB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7E94; ??$wrapped_invoke@P6APEAEPEAEPEBE@ZPEAEPEBEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBE@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___3a378c81702e2398(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7E94U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7EE8; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAE@ZPEAEPEBEPEAPEAEPEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAE@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___9572a339850d220e(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7EE8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB7F4C; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAPEAEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAPEAEPEAU__crt_locale_pointers@@@Z0123@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___b285e139ab66c25e(void* self, const void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7F4CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB7FB8; ??$wrapped_invoke@P6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char___49d3b2a08f2597ae(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7FB8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB801C; ??$wrapped_invoke@P6APEAEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_a4736149b19e94fe(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB801CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB801C; ??$wrapped_invoke@P6APEBEPEBE0PEAU__crt_locale_pointers@@@ZPEBEPEBEPEAU1@PEBE@__crt_state_management@@YAPEBEP6APEBEPEBE0PEAU__crt_locale_pointers@@@Z001@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__9590b9541d5e942a(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = const void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB801CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB8100; ??$wrapped_invoke@P6APEAEPEBEPEAU__crt_locale_pointers@@@ZPEBEPEAU1@PEAE@__crt_state_management@@YAPEAEP6APEAEPEBEPEAU__crt_locale_pointers@@@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_unsigned_char______cdecl____unsigned_char_c_170f283c8bd7ba2e(void* self, const void* p0, const void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8100U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB820C; ??$wrapped_invoke@P6APEAU_iobuf@@HPEBD@ZHPEBDPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEBD@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__char_const_68bc22eb8caf1942(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB820CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8260; ??$wrapped_invoke@P6APEAU_iobuf@@HPEB_W@ZHPEB_WPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@HPEB_W@ZH0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____int__wchar_t_co_22b2a31d6f5f687e(void* self, const void* p0, std::int32_t p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8260U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB82B4; ??$wrapped_invoke@P6APEAU_iobuf@@PEBD0H@ZPEBDPEBDHPEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEBD0H@Z00H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____char_const____c_02d31f3eebf84762(void* self, const void* p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB82B4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB8318; ??$wrapped_invoke@P6APEAU_iobuf@@PEB_W0PEAU1@@ZPEB_WPEB_WPEAU1@PEAU1@@__crt_state_management@@YAPEAU_iobuf@@P6APEAU1@PEB_W0PEAU1@@Z001@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_struct__iobuf______cdecl____wchar_t_const___01a7f18e42fe643e(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8318U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB83F0; ??$wrapped_invoke@P6APEAXPEBX0PEAIIP6AH00@Z@ZPEBXPEBXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBX0PEAIIP6AH00@Z@Z001I2@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void_const_8379e7c29a42139e(void* self, const void* p0, const void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, const void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB83F0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB84E4; ??$wrapped_invoke@P6APEAXPEBXPEAXPEAIIP6AH00@Z@ZPEBXPEAXPEAIIP6AH00@ZPEAX@__crt_state_management@@YAPEAXP6APEAXPEBXPEAXPEAIIP6AH00@Z@Z012I3@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_void______cdecl____void_const____void____un_2e636218538cafea(void* self, const void* p0, const void* p1, void* p2, void* p3, std::uint32_t p4, const void* p5) {
    using Fn = void* (*)(void*, const void*, const void*, void*, void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB84E4U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB85D8; ??$wrapped_invoke@P6APEA_WH@ZHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WH@ZH@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int___int__wchar_t(void* self, void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB85D8U)));
    return target(self, p0, p1);
}

// RVA 0xB861C; ??$wrapped_invoke@P6APEA_WPEA_WH@ZPEA_WHPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WH@Z0H@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____int___wcha_567a13fad7c5bb96(void* self, void* p0, void* p1, std::int32_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB861CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8670; ??$wrapped_invoke@P6APEA_WPEA_WPEB_W@ZPEA_WPEB_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_WPEB_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t_co_0e1f1e46b5c74ae8(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8670U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8718; ??$wrapped_invoke@P6APEA_WPEA_W_W@ZPEA_W_WPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEA_W_W@Z01@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____wchar_t____wchar_t____0e23c9be3eb1f5fc(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = void* (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8718U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB876C; ??$wrapped_invoke@P6APEA_WPEBJ@ZPEBJPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBJ@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____long_const_____long_const____wchar_t(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB876CU)));
    return target(self, p0, p1);
}

// RVA 0xB87B0; ??$wrapped_invoke@P6APEA_WPEBUtm@@@ZPEBU1@PEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEBUtm@@@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____struct_tm_const_____s_ae30a8435f5e43ba(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB87B0U)));
    return target(self, p0, p1);
}

// RVA 0xB87F4; ??$wrapped_invoke@P6APEA_WPEB_J@ZPEB_JPEA_W@__crt_state_management@@YAPEA_WP6APEA_WPEB_J@Z0@Z; PDB internal.
[[nodiscard]] inline void* crt_state_management_wrapped_invoke_wchar_t______cdecl____int64_t_const_____int_c0eb35c43ae1c6f6(void* self, const void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB87F4U)));
    return target(self, p0, p1);
}

// RVA 0xB8900; ??$wrapped_invoke@P6APEBEPEBEI@ZPEBEIPEBE@__crt_state_management@@YAPEBEP6APEBEPEBEI@Z0I@Z; PDB internal.
[[nodiscard]] inline const void* crt_state_management_wrapped_invoke_unsigned_char_const______cdecl____unsigned__80ee574d0d14b89a(void* self, const void* p0, const void* p1, std::uint32_t p2) {
    using Fn = const void* (*)(void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8900U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8960; ??$wrapped_invoke@P6AXII@ZIIX@__crt_state_management@@YAXP6AXII@ZII@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_int__unsigned_int_c78ed9f397aaf03a(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8960U)));
    target(self, p0, p1, p2);
}

// RVA 0xB89AC; ??$wrapped_invoke@P6AXK@ZKX@__crt_state_management@@YAXP6AXK@ZK@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_long___unsigned_long__void(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB89ACU)));
    target(self, p0, p1);
}

// RVA 0xB89E8; ??$wrapped_invoke@P6AXPEAD0H@ZPEADPEADHX@__crt_state_management@@YAXP6AXPEAD0H@Z00H@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char____int___char_dc3067b8dafa8a04(void* self, void* p0, void* p1, void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB89E8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xB8A48; ??$wrapped_invoke@P6AXPEADPEBD111@ZPEADPEBDPEBDPEBDPEBDX@__crt_state_management@@YAXP6AXPEADPEBD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char____char_const____char_e0e6146bc9e09e8e(void* self, const void* p0, void* p1, const void* p2, const void* p3, const void* p4, const void* p5) {
    using Fn = void (*)(void*, const void*, void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8A48U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB8AB8; ??$wrapped_invoke@P6AXPEAEPEBE@ZPEAEPEBEX@__crt_state_management@@YAXP6AXPEAEPEBE@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__bc332f247d4bbf36(void* self, const void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8AB8U)));
    target(self, p0, p1, p2);
}

// RVA 0xB8B08; ??$wrapped_invoke@P6AXPEAEPEBEPEAU__crt_locale_pointers@@@ZPEAEPEBEPEAU1@X@__crt_state_management@@YAXP6AXPEAEPEBEPEAU__crt_locale_pointers@@@Z012@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____unsigned_char____unsigned__6b4050665c3a1fb4(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8B08U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xB8B68; ??$wrapped_invoke@P6AXPEAU__timeb32@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb32@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb32____struct___timeb32___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8B68U)));
    target(self, p0, p1);
}

// RVA 0xB8BA8; ??$wrapped_invoke@P6AXPEAU__timeb64@@@ZPEAU1@X@__crt_state_management@@YAXP6AXPEAU__timeb64@@@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct___timeb64____struct___timeb64___void(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8BA8U)));
    target(self, p0, p1);
}

// RVA 0xB8BE8; ??$wrapped_invoke@P6AXPEAU_iobuf@@PEAD@ZPEAU1@PEADX@__crt_state_management@@YAXP6AXPEAU_iobuf@@PEAD@Z01@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____struct__iobuf____char______241fb502cd25f418(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8BE8U)));
    target(self, p0, p1, p2);
}

// RVA 0xB8C38; ??$wrapped_invoke@P6AXPEBD0PEAD@ZPEBDPEBDPEADX@__crt_state_management@@YAXP6AXPEBD0PEAD@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char_const___fb3aa1262bea9ba6(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8C38U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xB8C98; ??$wrapped_invoke@P6AXPEBDPEAD111@ZPEBDPEADPEADPEADPEADX@__crt_state_management@@YAXP6AXPEBDPEAD111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____char_const____char____char_b03e625530b8b44e(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8C98U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB8D08; ??$wrapped_invoke@P6AXPEB_W0PEA_W@ZPEB_WPEB_WPEA_WX@__crt_state_management@@YAXP6AXPEB_W0PEA_W@Z001@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t_c_d122afbf8c954344(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8D08U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xB8D68; ??$wrapped_invoke@P6AXPEB_W@ZPEB_WX@__crt_state_management@@YAXP6AXPEB_W@Z0@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const_____wchar_t_const____void(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8D68U)));
    target(self, p0, p1);
}

// RVA 0xB8DA8; ??$wrapped_invoke@P6AXPEB_WPEA_W111@ZPEB_WPEA_WPEA_WPEA_WPEA_WX@__crt_state_management@@YAXP6AXPEB_WPEA_W111@Z01111@Z; PDB internal.
inline void crt_state_management_wrapped_invoke_void____cdecl____wchar_t_const____wchar_t___452f440341b8e8fc(void* self, const void* p0, const void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = void (*)(void*, const void*, const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8DA8U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xB9B44; ?_sopen@@YAHQEBDHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__sopen(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9B44U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xC4028; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__ee0355b3fa0e7ece(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4028U)));
    return target(self);
}

// RVA 0xC40CC; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__953b99c4f974e981(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC40CCU)));
    return target(self);
}

// RVA 0xC468C; ?process_conversion_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__517300b5c778ca8b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC468CU)));
    return target(self);
}

// RVA 0xC478C; ?process_integer_specifier@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__5595728d54aa9c59(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC478CU)));
    return target(self, p0, p1);
}

// RVA 0xC485C; ?process_state@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC485CU)));
    return target(self);
}

// RVA 0xC494C; ?process_whitespace@?$input_processor@_WV?$stream_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__stream_input_adapter_wchar_t__a0b93d0fd2e81e11(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC494CU)));
    return target(self);
}

// RVA 0xC4C94; ??$extract_argument_from_va_list@PEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ@PEAU1?1??234@AEAA_NXZ@@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAUansi_string@?1??type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@1@AEAA_NXZ@@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_5f8678a30ec43486(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4C94U)));
    return target(self, p0);
}

// RVA 0xC4C94; ??$extract_argument_from_va_list@PEAXPEAX@?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__string_output_adap_60f2aa4435ad416e(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4C94U)));
    return target(self, p0);
}

// RVA 0xC4D4C; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__stream_output_adap_d49f51994cc871a3(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4D4CU)));
    return target(self, p0);
}

// RVA 0xC4E04; ??$type_case_integer@$07@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_a2b7b05773701f41(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC4E04U)));
    return target(self, p0);
}

// RVA 0xC5050; ??$type_case_integer@$07@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_3a807ddd8ec78cfb(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5050U)));
    return target(self, p0);
}

// RVA 0xC5404; ?process@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_484f285a1812d30f(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5404U)));
    return target(self);
}

// RVA 0xC5774; ?state_case_size@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_1c1be6f95b6f82f8(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5774U)));
    return target(self);
}

// RVA 0xC5904; ?type_case_Z@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_613dc6598fb39562(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5904U)));
    return target(self);
}

// RVA 0xC598C; ?type_case_Z@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972e9038ad0cba0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC598CU)));
    return target(self);
}

// RVA 0xC5A14; ?type_case_c_tchar@?$output_processor@_WV?$stream_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$stream_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__stream_output_adapter_wchar_beae0122c3c9833a(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5A14U)));
    return target(self, p0);
}

// RVA 0xC5B10; ?type_case_n@?$output_processor@DV?$stream_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__stream_output_adapter_char___c_0baf538150a2d39e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5B10U)));
    return target(self);
}

// RVA 0xC5BEC; ?type_case_n@?$output_processor@DV?$string_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__string_output_adapter_char___c_50104313ff7f979c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5BECU)));
    return target(self);
}

// RVA 0xC5CC8; ?type_case_n@?$output_processor@_WV?$string_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$string_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__string_output_adapter_wchar_d972dd038ad0b73c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5CC8U)));
    return target(self);
}

// RVA 0xC5DA4; ?update_field_width@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_bcfb282c6235b65b(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5DA4U)));
    return target(self);
}

// RVA 0xC5DA4; ?update_field_width@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_ec2e8445ccba0666(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5DA4U)));
    return target(self);
}

// RVA 0xC5DA4; ?update_field_width@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_2cd75e605d047e83(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5DA4U)));
    return target(self);
}

// RVA 0xC5EAC; ?update_precision@?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__console_output_adapte_8f38b50a5019b1a4(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5EACU)));
    return target(self);
}

// RVA 0xC5EAC; ?update_precision@?$positional_parameter_base@DV?$stream_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__stream_output_adapter_5dbb9425052b7481(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5EACU)));
    return target(self);
}

// RVA 0xC5EAC; ?update_precision@?$positional_parameter_base@DV?$string_output_adapter@D@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_char__class___crt_stdio_output__string_output_adapter_296b388611bb23fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC5EACU)));
    return target(self);
}

// RVA 0xC69EC; ?__crt_stdio_path_requires_backslash@@YA_NQEBD@Z; PDB internal.
[[nodiscard]] inline bool global___crt_stdio_path_requires_backslash_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC69ECU)));
    return target(p0);
}

// RVA 0xD1B3C; ??$extract_argument_from_va_list@_W_W@?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@IEAA_NAEA_W@Z; PDB internal.
[[nodiscard]] inline bool positional_parameter_base_wchar_t__class___crt_stdio_output__console_output_ada_42b26c4cbeaaa458(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1B3CU)));
    return target(self, p0);
}

// RVA 0xD1BF4; ??$type_case_integer@$07@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____9d039373a731c43b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1BF4U)));
    return target(self, p0);
}

// RVA 0xD1E40; ??$type_case_integer@$07@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ad97cc3a57d8b43b(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1E40U)));
    return target(self, p0);
}

// RVA 0xD20A8; ?process@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_char__class___crt_stdio_output__console_output_adapter_char____4ca5b571d3724d0a(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD20A8U)));
    return target(self);
}

// RVA 0xD23A8; ?process@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_aa4bf4697381ec96(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD23A8U)));
    return target(self);
}

// RVA 0xD261C; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____199455159b850b29(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD261CU)));
    return target(self);
}

// RVA 0xD27AC; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____1eb6217245f1593e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD27ACU)));
    return target(self);
}

// RVA 0xD293C; ?state_case_size@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$standard_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____455da1cc8290b7d9(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD293CU)));
    return target(self);
}

// RVA 0xD2ACC; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c6771d6e76e96a3d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD2ACCU)));
    return target(self);
}

// RVA 0xD2C80; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fd878f1b8361493e(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD2C80U)));
    return target(self);
}

// RVA 0xD2E34; ?state_case_size@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$standard_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_ac3fd6ade496fa4d(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD2E34U)));
    return target(self);
}

// RVA 0xD2FE8; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$format_validation_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a8990920bcaa99d0(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD2FE8U)));
    return target(self);
}

// RVA 0xD35B4; ?state_case_type@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____22ed356b6ee3b0ff(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD35B4U)));
    return target(self);
}

// RVA 0xD3B8C; ?state_case_type@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$format_validation_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_c41d31329db9f68c(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD3B8CU)));
    return target(self);
}

// RVA 0xD40D4; ?type_case_Z@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_f5ac7834bb54b660(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD40D4U)));
    return target(self);
}

// RVA 0xD415C; ?type_case_c_tchar@?$output_processor@_WV?$console_output_adapter@_W@__crt_stdio_output@@V?$positional_parameter_base@_WV?$console_output_adapter@_W@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_N_W@Z; PDB internal.
[[nodiscard]] inline bool output_processor_wchar_t__class___crt_stdio_output__console_output_adapter_wcha_fcc957671ba581b4(void* self, std::uint16_t p0) {
    using Fn = bool (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD415CU)));
    return target(self, p0);
}

// RVA 0xD4258; ?type_case_n@?$output_processor@DV?$console_output_adapter@D@__crt_stdio_output@@V?$positional_parameter_base@DV?$console_output_adapter@D@__crt_stdio_output@@@2@@__crt_stdio_output@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool output_processor_char__class___crt_stdio_output__console_output_adapter_char____a4798f8eb52bb1fc(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD4258U)));
    return target(self);
}

// RVA 0xD4334; ?write_character@?$output_adapter_common@_WV?$console_output_adapter@_W@__crt_stdio_output@@@__crt_stdio_output@@QEBAX_WQEAHAEAV__crt_cached_ptd_host@@@Z; PDB internal.
inline void output_adapter_common_wchar_t__class___crt_stdio_output__console_output_adapter_58fc4b6b72a44b32(const void* self, std::uint16_t p0, const void* p1, void* p2) {
    using Fn = void (*)(const void*, std::uint16_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD4334U)));
    target(self, p0, p1, p2);
}

// RVA 0xD626C; ??$process_floating_point_specifier_t@M@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_4faf0a58a93e43b3(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD626CU)));
    return target(self);
}

// RVA 0xD6310; ??$process_floating_point_specifier_t@M@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_521a1c40b53dc3ef(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6310U)));
    return target(self);
}

// RVA 0xD63B4; ??$process_floating_point_specifier_t@N@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_d6823719e55b1e8a(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD63B4U)));
    return target(self);
}

// RVA 0xD645C; ??$process_floating_point_specifier_t@N@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_eef8586645fac646(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD645CU)));
    return target(self);
}

// RVA 0xD69EC; ??R<lambda_010354a0ba624beda16b647d91afbe6e>@@QEBA@XZ; PDB internal.
inline void lambda_010354a0ba624beda16b647d91afbe6e__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD69ECU)));
    target(self);
}

// RVA 0xD69EC; ??R<lambda_0557a7c4a8c11f342041f9093932102f>@@QEBA@XZ; PDB internal.
inline void lambda_0557a7c4a8c11f342041f9093932102f__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD69ECU)));
    target(self);
}

// RVA 0xD69EC; ??R<lambda_51fe386bff0e7ee6313a78db88c8dbac>@@QEBA@XZ; PDB internal.
inline void lambda_51fe386bff0e7ee6313a78db88c8dbac__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD69ECU)));
    target(self);
}

// RVA 0xD6A34; ??R<lambda_4f1e3768719ab1dcfe496ac0e231901d>@@QEBA@XZ; PDB internal.
inline void lambda_4f1e3768719ab1dcfe496ac0e231901d__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6A34U)));
    target(self);
}

// RVA 0xD6A34; ??R<lambda_941c4bf3aea7f041a92a83121c3e0f82>@@QEBA@XZ; PDB internal.
inline void lambda_941c4bf3aea7f041a92a83121c3e0f82__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6A34U)));
    target(self);
}

// RVA 0xD6A34; ??R<lambda_a100d704ae63dafb338e20f72ea9fde9>@@QEBA@XZ; PDB internal.
inline void lambda_a100d704ae63dafb338e20f72ea9fde9__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6A34U)));
    target(self);
}

// RVA 0xD6A80; ?get@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAADXZ; PDB internal.
[[nodiscard]] inline std::int8_t input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____get(void* self) {
    using Fn = std::int8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6A80U)));
    return target(self);
}

// RVA 0xD6B60; ?process@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6B60U)));
    return target(self);
}

// RVA 0xD6C00; ?process_conversion_specifier@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t_7b15f58341b400ca(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6C00U)));
    return target(self);
}

// RVA 0xD6D00; ?process_integer_specifier@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NI_N@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_7bf048b91fcdd0b6(void* self, std::uint32_t p0, bool p1) {
    using Fn = bool (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6D00U)));
    return target(self, p0, p1);
}

// RVA 0xD6DD0; ?process_literal_character_tchar@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_ND@Z; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____pr_293ef41271d9c3a3(void* self, std::int8_t p0) {
    using Fn = bool (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6DD0U)));
    return target(self, p0);
}

// RVA 0xD6E44; ?process_state@?$input_processor@_WV?$console_input_adapter@_W@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_wchar_t__class___crt_stdio_input__console_input_adapter_wchar_t____process_state(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6E44U)));
    return target(self);
}

// RVA 0xD6F34; ?process_whitespace@?$input_processor@DV?$console_input_adapter@D@__crt_stdio_input@@@__crt_stdio_input@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_processor_char__class___crt_stdio_input__console_input_adapter_char____process_whitespace(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6F34U)));
    return target(self);
}

// RVA 0xD6F8C; ?unget@?$input_adapter_character_source@V?$console_input_adapter@D@__crt_stdio_input@@@__crt_strtox@@QEAAXD@Z; PDB internal.
inline void input_adapter_character_source_class___crt_stdio_input__console_input_adapter_char____unget(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6F8CU)));
    target(self, p0);
}

// RVA 0xDEF74; ??$__acrt_get_current_directory_narrow_acp_or_utf8@U__crt_win32_buffer_internal_dynamic_resizing@@@@YAHAEAV?$__crt_win32_buffer@DU__crt_win32_buffer_internal_dynamic_resizing@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global___acrt_get_current_directory_narrow_acp_or_utf8_struct___crt_win32_buffe_2bda7495da2fa8fc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDEF74U)));
    return target(p0);
}

// RVA 0xE8548; ??$append@VDNameStatusNode@@@DName@@AEAAXPEBVDNameStatusNode@@@Z; PDB internal.
inline void DName_append_class_DNameStatusNode(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE8548U)));
    target(self, p0);
}

// RVA 0xE85AC; ??$doPchar@$01@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_2(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE85ACU)));
    target(self, p0, p1);
}

// RVA 0xE85AC; ??$doPchar@$0A@@DName@@AEAAXPEBDH@Z; PDB internal.
inline void DName_doPchar_0(void* self, const void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE85ACU)));
    target(self, p0, p1);
}

// RVA 0xE88F8; ??_5DName@@QEAAAEAV0@AEBV0@@Z; PDB internal.
[[nodiscard]] inline void* DName_operator_4(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE88F8U)));
    return target(self, p0);
}

// RVA 0xE97F0; ?doPchar@DName@@AEAAXD@Z; PDB internal.
inline void DName_doPchar(void* self, std::int8_t p0) {
    using Fn = void (*)(void*, std::int8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE97F0U)));
    target(self, p0);
}

// RVA 0xEABAC; ?getLastChar@DName@@QEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DName_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEABACU)));
    return target(self);
}

// RVA 0xEABD0; ?getLastChar@DNameStatusNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t DNameStatusNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEABD0U)));
    return target(self);
}

// RVA 0xEABF0; ?getLastChar@charNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t charNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEABF0U)));
    return target(self);
}

// RVA 0xEAC00; ?getLastChar@pDNameNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pDNameNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAC00U)));
    return target(self);
}

// RVA 0xEAC20; ?getLastChar@pairNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pairNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAC20U)));
    return target(self);
}

// RVA 0xEAC60; ?getLastChar@pcharNode@@UEBADXZ; PDB internal.
[[nodiscard]] inline std::int8_t pcharNode_getLastChar(const void* self) {
    using Fn = std::int8_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAC60U)));
    return target(self);
}

// RVA 0xEBCF0; ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* DNameStatusNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEBCF0U)));
    return target(self, p0, p1);
}

// RVA 0xEBD40; ?getString@charNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* charNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEBD40U)));
    return target(self, p0, p1);
}

// RVA 0xEBD60; ?getString@pDNameNode@@UEBAPEADPEAD0@Z; PDB internal.
[[nodiscard]] inline void* pDNameNode_getString(const void* self, void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEBD60U)));
    return target(self, p0, p1);
}

// RVA 0xEC9AC; ?getTypeEncoding@UnDecorator@@CAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t UnDecorator_getTypeEncoding() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC9ACU)));
    return target();
}

// RVA 0xED1E0; ?length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED1E0U)));
    return target(self);
}

// RVA 0xED1E0; ?raw_length@DNameStatusNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DNameStatusNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED1E0U)));
    return target(self);
}

// RVA 0xED1F0; ?raw_length@pDNameNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pDNameNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED1F0U)));
    return target(self);
}

// RVA 0xED200; ?raw_length@pairNode@@UEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t pairNode_raw_length(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED200U)));
    return target(self);
}

} // namespace windissect_calls
