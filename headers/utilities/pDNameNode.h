#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 5 member(s).
class pDNameNode {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLastChar@pDNameNode@@UEBADXZ
    virtual char getLastChar() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?getString@pDNameNode@@UEBAPEADPEAD0@Z
    virtual char * getString(char *, char *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?length@pDNameNode@@UEBAHXZ
    virtual int length() const;
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0pDNameNode@@QEAA@PEAVDName@@@Z
    pDNameNode(DName *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?raw_length@pDNameNode@@UEBAHXZ
    virtual int raw_length() const;
};
