#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 4 member(s).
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
    // Category: Method | Source: PDB Internal
    // Symbol: ?raw_length@pairNode@@UEBAHXZ
    virtual int raw_length() const;
};
