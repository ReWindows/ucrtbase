#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 3 member(s).
class _expandlocale_locale_name_cache {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?commit_locale_name@_expandlocale_locale_name_cache@@QEAAXQEB_W_K@Z
    void commit_locale_name(wchar_t const * const, uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?commit_locale_name_cache_already_updated@_expandlocale_locale_name_cache@@QEAAXQEB_W_K@Z
    void commit_locale_name_cache_already_updated(wchar_t const * const, uint64_t);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1_expandlocale_locale_name_cache@@QEAA@XZ
    ~_expandlocale_locale_name_cache();
};
