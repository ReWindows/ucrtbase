#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 6 member(s).
class pcharNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@pcharNode@@UEBADXZ
    virtual char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@pcharNode@@UEBAPEADPEAD0@Z
    virtual char * getString(char *, char *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?length@pcharNode@@UEBAHXZ
    virtual int length() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?raw_length@pcharNode@@UEBAHXZ
    virtual int raw_length() const;
};
