#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 3 member(s).
class pairNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@pairNode@@UEBADXZ
    virtual char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@pairNode@@UEBAPEADPEAD0@Z
    virtual char * getString(char *, char *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?length@pairNode@@UEBAHXZ
    virtual int length() const;
};
