#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 4 member(s).
class __crt_cached_ptd_host {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0__crt_cached_ptd_host@@QEAA@QEAU__crt_locale_pointers@@@Z
    __crt_cached_ptd_host(__crt_locale_pointers * const);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1__crt_cached_ptd_host@@QEAA@XZ
    ~__crt_cached_ptd_host();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?force_synchronize_per_thread_data@__crt_cached_ptd_host@@AEAAPEAU__acrt_ptd@@XZ
    __acrt_ptd * force_synchronize_per_thread_data();
    // Category: Method | Source: PDB Internal
    // Symbol: ?update_locale_slow@__crt_cached_ptd_host@@AEAAXXZ
    void update_locale_slow();
};
