#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 52 member(s).
class UnDecorator {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?UScore@UnDecorator@@SA?AUStringLiteral@@W4Tokens@@@Z
    static StringLiteral UScore(int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0UnDecorator@@QEAA@PEBDP6APEADJ@ZK@Z
    UnDecorator(char const *, char * ( *)(long), unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z
    char * getUndecoratedName(char *, int);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?composeDeclaration@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName composeDeclaration(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getAddressOf@UnDecorator@@CA?AVDName@@XZ
    static DName getAddressOf();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentList@UnDecorator@@CA?AVDName@@XZ
    static DName getArgumentList();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentTypes@UnDecorator@@CA?AVDName@@XZ
    static DName getArgumentTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayAccess@UnDecorator@@CA?AVDName@@XZ
    static DName getArrayAccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayObject@UnDecorator@@CA?AVDName@@XZ
    static DName getArrayObject();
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
    // Symbol: ?getDataIndirectType@UnDecorator@@CA?AVDName@@AEBV2@W4IndirectionKind@@0H@Z
    static DName getDataIndirectType(DName const &, int, DName const &, int);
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
    // Symbol: ?getExtendedDataIndirectType@UnDecorator@@CA?AVDName@@AEAW4IndirectionKind@@AEA_NH@Z
    static DName getExtendedDataIndirectType(int &, bool &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getExternalDataType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getExternalDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getFloatingPoint@UnDecorator@@CA?AVDName@@H@Z
    static DName getFloatingPoint(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getFunctionIndirectType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getFunctionIndirectType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getMemberAccess@UnDecorator@@CA?AVDName@@XZ
    static DName getMemberAccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getNoexcept@UnDecorator@@CA?AVDName@@XZ
    static DName getNoexcept();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getOperatorName@UnDecorator@@CA?AVDName@@_NPEA_N@Z
    static DName getOperatorName(bool, bool *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPointerToMember@UnDecorator@@CA?AVDName@@XZ
    static DName getPointerToMember();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPrimaryDataType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getPrimaryDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefDataType@UnDecorator@@CA?AVDName@@AEBV2@H@Z
    static DName getPtrRefDataType(DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefType@UnDecorator@@CA?AVDName@@AEBV2@0W4IndirectionKind@@@Z
    static DName getPtrRefType(DName const &, DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getRestrictionSpec@UnDecorator@@CA?AVDName@@XZ
    static DName getRestrictionSpec();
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
    // Symbol: ?getStringEncoding@UnDecorator@@CA?AVDName@@W4PrefixKind@@H@Z
    static DName getStringEncoding(int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getStringObject@UnDecorator@@CA?AVDName@@XZ
    static DName getStringObject();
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
    // Symbol: ?getThisType@UnDecorator@@CA?AVDName@@XZ
    static DName getThisType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getThrowTypes@UnDecorator@@CA?AVDName@@XZ
    static DName getThrowTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTypeEncoding@UnDecorator@@CAHXZ
    static int getTypeEncoding();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getUnionObject@UnDecorator@@CA?AVDName@@XZ
    static DName getUnionObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getValueObject@UnDecorator@@CA?AVDName@@XZ
    static DName getValueObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getVfTableType@UnDecorator@@CA?AVDName@@AEBV2@@Z
    static DName getVfTableType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getZName@UnDecorator@@CA?AVDName@@_N0@Z
    static DName getZName(bool, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?get_current_character_and_increment_buffer@UnDecorator@@CADXZ
    static char get_current_character_and_increment_buffer();
    // Category: Method | Source: PDB Internal
    // Symbol: ?increment_buffer@UnDecorator@@CA_N_K@Z
    static bool increment_buffer(uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?parseDecoratedName@UnDecorator@@CA?AVDName@@XZ
    static DName parseDecoratedName();
};
