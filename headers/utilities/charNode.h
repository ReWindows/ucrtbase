#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 4 member(s).
class charNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@charNode@@UEBADXZ
    virtual char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@charNode@@UEBAPEADPEAD0@Z
    virtual char * getString(char *, char *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?length@charNode@@UEBAHXZ
    virtual int length() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?raw_length@charNode@@UEBAHXZ
    virtual int raw_length() const;
};
