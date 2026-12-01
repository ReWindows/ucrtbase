#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 31 member(s).
class DName {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@W4DNameStatus@@@Z
    DName(UnDecorator *, int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@D@Z
    DName(UnDecorator *, char);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@@Z
    DName(UnDecorator *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@AEAPEBDD@Z
    DName(UnDecorator *, char const * &, char);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@AEBUStringLiteral@@@Z
    DName(UnDecorator *, StringLiteral const &);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@PEAV0@@Z
    DName(UnDecorator *, DName *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@_J@Z
    DName(UnDecorator *, int64_t);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DName@@QEAA@PEAVUnDecorator@@_K@Z
    DName(UnDecorator *, uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@DName@@QEBADXZ
    char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@DName@@QEBAPEADPEADH@Z
    char * getString(char *, int) const;
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?doPchar@DName@@AEAAXD@Z
    void doPchar(char);
};
