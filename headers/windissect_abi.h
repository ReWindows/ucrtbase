// Windissect recovered ABI metadata. DO NOT EDIT.
// Portable across C++17, C++20, C++23, and C++26 draft modes.
#pragma once
#include <cstddef>
#include <cstdint>

namespace windissect_abi {
struct TypeLayout { const char* name; std::uint64_t size; const char* kind; };
struct FieldLayout { const char* owner; const char* name; std::uint32_t type_index; std::uint64_t offset; bool is_static; };
struct FieldObservation { const char* owner; const char* suggested_name; std::uint64_t offset; std::uint32_t width; const char* access; std::uint32_t evidence_rva; const char* evidence_symbol; const char* confidence; };
struct BaseLayout { const char* derived; const char* base; std::int64_t offset; bool is_virtual; const char* evidence; const char* confidence; };
struct VTableLayout { const char* name; std::uint32_t rva; std::uint32_t slots; const char* evidence; const char* confidence; };
struct VTableSlotLayout { std::uint32_t table_rva; std::uint32_t slot; std::uint32_t target_rva; const char* target_id; const char* target_name; bool ambiguous; std::int32_t this_adjustment; };

inline constexpr TypeLayout types[] = {
    {".?AVDNameStatusNode@@", 0ULL, "class"},
    {".?AV__non_rtti_object@std@@", 0ULL, "class"},
    {".?AVbad_cast@std@@", 0ULL, "class"},
    {".?AVbad_exception@std@@", 0ULL, "class"},
    {".?AVbad_typeid@std@@", 0ULL, "class"},
    {".?AVcharNode@@", 0ULL, "class"},
    {".?AVexception@std@@", 0ULL, "class"},
    {".?AVpDNameNode@@", 0ULL, "class"},
    {".?AVpairNode@@", 0ULL, "class"},
    {".?AVpcharNode@@", 0ULL, "class"},
    {".?AVtype_info@@", 0ULL, "class"},
    {nullptr, 0, nullptr},
};
inline constexpr std::size_t type_count = (sizeof(types) / sizeof(types[0])) - 1;
inline constexpr FieldLayout fields[] = {
    {nullptr, nullptr, 0, 0, false},
};
inline constexpr std::size_t field_count = (sizeof(fields) / sizeof(fields[0])) - 1;
inline constexpr FieldObservation field_observations[] = {
    {nullptr, nullptr, 0, 0, nullptr, 0, nullptr, nullptr},
};
inline constexpr std::size_t field_observation_count = (sizeof(field_observations) / sizeof(field_observations[0])) - 1;
inline constexpr BaseLayout bases[] = {
    {".?AVDNameStatusNode@@", ".?AVDNameStatusNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVDNameStatusNode@@", ".?AVDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AV__non_rtti_object@std@@", ".?AV__non_rtti_object@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AV__non_rtti_object@std@@", ".?AVbad_typeid@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AV__non_rtti_object@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_cast@std@@", ".?AVbad_cast@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_cast@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_exception@std@@", ".?AVbad_exception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_exception@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_typeid@std@@", ".?AVbad_typeid@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_typeid@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVcharNode@@", ".?AVcharNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVcharNode@@", ".?AVDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVexception@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpDNameNode@@", ".?AVpDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpDNameNode@@", ".?AVDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpairNode@@", ".?AVpairNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpairNode@@", ".?AVDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpcharNode@@", ".?AVpcharNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVpcharNode@@", ".?AVDNameNode@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVtype_info@@", ".?AVtype_info@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {nullptr, nullptr, -1, false, nullptr, nullptr},
};
inline constexpr std::size_t base_count = (sizeof(bases) / sizeof(bases[0])) - 1;
inline constexpr VTableLayout vtables[] = {
    {"const pcharNode::`vftable'", 0xF9638U, 4U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const charNode::`vftable'", 0xF9660U, 4U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const type_info::`vftable'", 0xF9798U, 1U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const pairNode::`vftable'", 0xF9898U, 4U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::exception::`vftable'", 0xF9B70U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::bad_exception::`vftable'", 0xF9B88U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::bad_cast::`vftable'", 0xF9BA0U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::bad_typeid::`vftable'", 0xF9BB8U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::__non_rtti_object::`vftable'", 0xF9BD0U, 3U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const DNameStatusNode::`vftable'", 0xFA418U, 4U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const pDNameNode::`vftable'", 0xFA440U, 4U, "msvc-??_7-plus-pe-rdata", "likely"},
    {nullptr, 0, 0, nullptr, nullptr},
};
inline constexpr std::size_t vtable_count = (sizeof(vtables) / sizeof(vtables[0])) - 1;
inline constexpr VTableSlotLayout vtable_slots[] = {
    {0xF9638U, 0U, 0x96E00U, nullptr, nullptr, true, 0},
    {0xF9638U, 1U, 0x96E00U, nullptr, nullptr, true, 0},
    {0xF9638U, 2U, 0xEA680U, "?getLastChar@pcharNode@@UEBADXZ", "public: virtual char __cdecl pcharNode::getLastChar(void) const", false, 0},
    {0xF9638U, 3U, 0x86850U, "?getString@pcharNode@@UEBAPEADPEAD0@Z", "public: virtual char * __cdecl pcharNode::getString(char *, char *) const", false, 0},
    {0xF9660U, 0U, 0x9BBA0U, nullptr, nullptr, true, 0},
    {0xF9660U, 1U, 0x9BBA0U, nullptr, nullptr, true, 0},
    {0xF9660U, 2U, 0xEA610U, "?getLastChar@charNode@@UEBADXZ", "public: virtual char __cdecl charNode::getLastChar(void) const", false, 0},
    {0xF9660U, 3U, 0xEB760U, "?getString@charNode@@UEBAPEADPEAD0@Z", "public: virtual char * __cdecl charNode::getString(char *, char *) const", false, 0},
    {0xF9798U, 0U, 0xB3A60U, nullptr, nullptr, true, 0},
    {0xF9898U, 0U, 0x8BC20U, "?length@pairNode@@UEBAHXZ", "public: virtual int __cdecl pairNode::length(void) const", false, 0},
    {0xF9898U, 1U, 0xECC20U, "?raw_length@pairNode@@UEBAHXZ", "public: virtual int __cdecl pairNode::raw_length(void) const", false, 0},
    {0xF9898U, 2U, 0xEA640U, "?getLastChar@pairNode@@UEBADXZ", "public: virtual char __cdecl pairNode::getLastChar(void) const", false, 0},
    {0xF9898U, 3U, 0x90EB0U, "?getString@pairNode@@UEBAPEADPEAD0@Z", "public: virtual char * __cdecl pairNode::getString(char *, char *) const", false, 0},
    {0xF9B70U, 0U, 0xB05B0U, nullptr, nullptr, true, 0},
    {0xF9B70U, 1U, 0xB15E0U, "?what@exception@std@@UEBAPEBDXZ", "public: virtual char const * __cdecl std::exception::what(void) const", false, 0},
    {0xF9B88U, 0U, 0xB05B0U, nullptr, nullptr, true, 0},
    {0xF9B88U, 1U, 0xB15E0U, "?what@exception@std@@UEBAPEBDXZ", "public: virtual char const * __cdecl std::exception::what(void) const", false, 0},
    {0xF9BA0U, 0U, 0xB05B0U, nullptr, nullptr, true, 0},
    {0xF9BA0U, 1U, 0xB15E0U, "?what@exception@std@@UEBAPEBDXZ", "public: virtual char const * __cdecl std::exception::what(void) const", false, 0},
    {0xF9BB8U, 0U, 0xB05B0U, nullptr, nullptr, true, 0},
    {0xF9BB8U, 1U, 0xB15E0U, "?what@exception@std@@UEBAPEBDXZ", "public: virtual char const * __cdecl std::exception::what(void) const", false, 0},
    {0xF9BD0U, 0U, 0xB05B0U, nullptr, nullptr, true, 0},
    {0xF9BD0U, 1U, 0xB15E0U, "?what@exception@std@@UEBAPEBDXZ", "public: virtual char const * __cdecl std::exception::what(void) const", false, 0},
    {0xF9BD0U, 2U, 0xECF10U, nullptr, nullptr, true, 0},
    {0xFA418U, 0U, 0xECC00U, nullptr, nullptr, true, 0},
    {0xFA418U, 1U, 0xECC00U, nullptr, nullptr, true, 0},
    {0xFA418U, 2U, 0xEA5F0U, "?getLastChar@DNameStatusNode@@UEBADXZ", "public: virtual char __cdecl DNameStatusNode::getLastChar(void) const", false, 0},
    {0xFA418U, 3U, 0xEB710U, "?getString@DNameStatusNode@@UEBAPEADPEAD0@Z", "public: virtual char * __cdecl DNameStatusNode::getString(char *, char *) const", false, 0},
    {0xFA440U, 0U, 0x9B670U, "?length@pDNameNode@@UEBAHXZ", "public: virtual int __cdecl pDNameNode::length(void) const", false, 0},
    {0xFA440U, 1U, 0xECC10U, "?raw_length@pDNameNode@@UEBAHXZ", "public: virtual int __cdecl pDNameNode::raw_length(void) const", false, 0},
    {0xFA440U, 2U, 0xEA620U, "?getLastChar@pDNameNode@@UEBADXZ", "public: virtual char __cdecl pDNameNode::getLastChar(void) const", false, 0},
    {0xFA440U, 3U, 0xEB780U, "?getString@pDNameNode@@UEBAPEADPEAD0@Z", "public: virtual char * __cdecl pDNameNode::getString(char *, char *) const", false, 0},
    {0, 0, 0, nullptr, nullptr, true, 0},
};
inline constexpr std::size_t vtable_slot_count = (sizeof(vtable_slots) / sizeof(vtable_slots[0])) - 1;
}
