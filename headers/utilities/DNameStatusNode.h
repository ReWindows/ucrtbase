#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 4 member(s).
class DNameStatusNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@DNameStatusNode@@UEBADXZ
    virtual char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@DNameStatusNode@@UEBAPEADPEAD0@Z
    virtual char * getString(char *, char *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?length@DNameStatusNode@@UEBAHXZ
    virtual int length() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?make@DNameStatusNode@@SAPEAV1@W4DNameStatus@@@Z
    static DNameStatusNode * make(int);
};
