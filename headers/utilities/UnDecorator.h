#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 39 member(s).
class UnDecorator {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z
    char * getUndecoratedName(char *, int);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?composeDeclaration@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName composeDeclaration(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentList@UnDecorator@@CA?AVDName@@XZ
    static DName getArgumentList();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentTypes@UnDecorator@@CA?AVDName@@XZ
    static DName getArgumentTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getArrayType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getBasedType@UnDecorator@@CA?AVDName@@XZ
    static DName getBasedType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getBasicDataType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getBasicDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getCallingConvention@UnDecorator@@CA?AVDName@@XZ
    static DName getCallingConvention();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDataIndirectType@UnDecorator@@CA?AVDName@@AEBV2@PEBD0H@Z
    static DName getDataIndirectType(DName const &, char const *, DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDataType@UnDecorator@@CA?AVDName@@PEAV2@@Z
    static DName getDataType(DName *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDecoratedName@UnDecorator@@CA?AVDName@@XZ
    static DName getDecoratedName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDimension@UnDecorator@@CA?AVDName@@_N@Z
    static DName getDimension(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getECSUDataType@UnDecorator@@CA?AVDName@@XZ
    static DName getECSUDataType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getEnumType@UnDecorator@@CA?AVDName@@XZ
    static DName getEnumType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getExtendedDataIndirectType@UnDecorator@@CA?AVDName@@AEAPEBDAEA_NH@Z
    static DName getExtendedDataIndirectType(char const * &, bool &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getExternalDataType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getExternalDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getFunctionIndirectType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getFunctionIndirectType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getLexicalFrame@UnDecorator@@CA?AVDName@@XZ
    static DName getLexicalFrame();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getNoexcept@UnDecorator@@CA?AVDName@@XZ
    static DName getNoexcept();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getNumberOfDimensions@UnDecorator@@CAHXZ
    static int getNumberOfDimensions();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getOperatorName@UnDecorator@@CA?AVDName@@_NPEA_N@Z
    static DName getOperatorName(bool, bool *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPrimaryDataType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getPrimaryDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefDataType@UnDecorator@@CA?AVDName@@AEBV2@H@Z
    static DName getPtrRefDataType(DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefType@UnDecorator@@CA?AVDName@@AEBV2@0PEBD@Z
    static DName getPtrRefType(DName const &, DName const &, char const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getReturnType@UnDecorator@@CA?AVDName@@PEAV2@@Z
    static DName getReturnType(DName *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getScope@UnDecorator@@CA?AVDName@@XZ
    static DName getScope();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getScopedName@UnDecorator@@CA?AVDName@@XZ
    static DName getScopedName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getSignedDimension@UnDecorator@@CA?AVDName@@XZ
    static DName getSignedDimension();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getStringEncoding@UnDecorator@@CA?AVDName@@PEBDH@Z
    static DName getStringEncoding(char const *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getSymbolName@UnDecorator@@CA?AVDName@@XZ
    static DName getSymbolName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateArgumentList@UnDecorator@@CA?AVDName@@XZ
    static DName getTemplateArgumentList();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateName@UnDecorator@@CA?AVDName@@_N@Z
    static DName getTemplateName(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateNonTypeArgument@UnDecorator@@CA?AVDName@@XZ
    static DName getTemplateNonTypeArgument();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateTypeArgument@UnDecorator@@CA?AVDName@@XZ
    static DName getTemplateTypeArgument();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getThrowTypes@UnDecorator@@CA?AVDName@@XZ
    static DName getThrowTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTypeEncoding@UnDecorator@@CAHXZ
    static int getTypeEncoding();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getVfTableType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getVfTableType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getZName@UnDecorator@@CA?AVDName@@_N0@Z
    static DName getZName(bool, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?parseDecoratedName@UnDecorator@@CA?AVDName@@XZ
    static DName parseDecoratedName();
};
