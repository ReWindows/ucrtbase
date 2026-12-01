#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 5 member(s).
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
    // Symbol: ?make@DNameStatusNode@@SAPEBV1@W4DNameStatus@@@Z
    static DNameStatusNode const * make(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?raw_length@DNameStatusNode@@UEBAHXZ
    virtual int raw_length() const;
};
