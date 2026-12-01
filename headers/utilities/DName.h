#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 17 member(s).
class DName {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@AEAPEBDD@Z
    DName(char const * &, char);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@AEBV0@@Z
    DName(DName const &);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@D@Z
    DName(char);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAV0@@Z
    DName(DName *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEBD@Z
    DName(char const *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@W4DNameStatus@@@Z
    DName(int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@_J@Z
    DName(int64_t);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@_K@Z
    DName(uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@DName@@QEBAPEADPEADH@Z
    char * getString(char *, int) const;
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?append@DName@@AEAAXPEAVDNameNode@@@Z
    void append(DNameNode *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?doPchar@DName@@AEAAXPEBDH@Z
    void doPchar(char const *, int);
};
