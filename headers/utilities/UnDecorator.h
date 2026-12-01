#pragma once
#include "../windissect_forwards.h"

// Reconstructed from ucrtbase.dll by Windissect. 57 member(s).
class UnDecorator {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?UScore@UnDecorator@@QEAA?AUStringLiteral@@W4Tokens@@@Z
    StringLiteral UScore(int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0UnDecorator@@QEAA@PEBDP6APEADJ@ZKP6APEAX_K@ZP6AXPEAX@Z@Z
    UnDecorator(char const *, char * ( *)(long), unsigned long, void * ( *)(uint64_t), void ( *)(void *));
    // Category: Method | Source: PDB Internal
    // Symbol: ?doNameOnly@UnDecorator@@QEAAHXZ
    int doNameOnly();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getUndecoratedName@UnDecorator@@QEAAPEADPEADH@Z
    char * getUndecoratedName(char *, int);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?composeDeclaration@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName composeDeclaration(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getAddressOf@UnDecorator@@AEAA?AVDName@@XZ
    DName getAddressOf();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentList@UnDecorator@@AEAA?AVDName@@XZ
    DName getArgumentList();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArgumentTypes@UnDecorator@@AEAA?AVDName@@XZ
    DName getArgumentTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayAccess@UnDecorator@@AEAA?AVDName@@XZ
    DName getArrayAccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayObject@UnDecorator@@AEAA?AVDName@@XZ
    DName getArrayObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getArrayType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getArrayType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getBasedType@UnDecorator@@AEAA?AVDName@@XZ
    DName getBasedType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getBasicDataType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getBasicDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getCallingConvention@UnDecorator@@AEAA?AVDName@@XZ
    DName getCallingConvention();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDataIndirectType@UnDecorator@@AEAA?AVDName@@AEBV2@W4IndirectionKind@@0H@Z
    DName getDataIndirectType(DName const &, int, DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDataType@UnDecorator@@AEAA?AVDName@@PEAV2@@Z
    DName getDataType(DName *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDecoratedName@UnDecorator@@AEAA?AVDName@@XZ
    DName getDecoratedName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDimension@UnDecorator@@AEAA?AVDName@@_N@Z
    DName getDimension(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getDispatchTarget@UnDecorator@@AEAA?AVDName@@XZ
    DName getDispatchTarget();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getECSUDataType@UnDecorator@@AEAA?AVDName@@XZ
    DName getECSUDataType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getEnumType@UnDecorator@@AEAA?AVDName@@XZ
    DName getEnumType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getExtendedDataIndirectType@UnDecorator@@AEAA?AVDName@@AEAW4IndirectionKind@@AEA_NH@Z
    DName getExtendedDataIndirectType(int &, bool &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getExternalDataType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getExternalDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getFloatingPoint@UnDecorator@@AEAA?AVDName@@H@Z
    DName getFloatingPoint(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getFunctionIndirectType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getFunctionIndirectType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getMemberAccess@UnDecorator@@AEAA?AVDName@@XZ
    DName getMemberAccess();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getNoexcept@UnDecorator@@AEAA?AVDName@@XZ
    DName getNoexcept();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getNumberOfDimensions@UnDecorator@@AEAAHXZ
    int getNumberOfDimensions();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getOperatorName@UnDecorator@@AEAA?AVDName@@_NPEA_N@Z
    DName getOperatorName(bool, bool *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPointerToMember@UnDecorator@@AEAA?AVDName@@XZ
    DName getPointerToMember();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPrimaryDataType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getPrimaryDataType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefDataType@UnDecorator@@AEAA?AVDName@@AEBV2@H@Z
    DName getPtrRefDataType(DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getPtrRefType@UnDecorator@@AEAA?AVDName@@AEBV2@0W4IndirectionKind@@@Z
    DName getPtrRefType(DName const &, DName const &, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getRestrictionSpec@UnDecorator@@AEAA?AVDName@@XZ
    DName getRestrictionSpec();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getReturnType@UnDecorator@@AEAA?AVDName@@PEAV2@@Z
    DName getReturnType(DName *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getScope@UnDecorator@@AEAA?AVDName@@XZ
    DName getScope();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getScopedName@UnDecorator@@AEAA?AVDName@@XZ
    DName getScopedName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getSignedDimension@UnDecorator@@AEAA?AVDName@@XZ
    DName getSignedDimension();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getStringEncoding@UnDecorator@@AEAA?AVDName@@W4PrefixKind@@H@Z
    DName getStringEncoding(int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getStringObject@UnDecorator@@AEAA?AVDName@@XZ
    DName getStringObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getSymbolName@UnDecorator@@AEAA?AVDName@@XZ
    DName getSymbolName();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateArgumentList@UnDecorator@@AEAA?AVDName@@XZ
    DName getTemplateArgumentList();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateName@UnDecorator@@AEAA?AVDName@@_N@Z
    DName getTemplateName(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateNonTypeArgument@UnDecorator@@AEAA?AVDName@@XZ
    DName getTemplateNonTypeArgument();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTemplateTypeArgument@UnDecorator@@AEAA?AVDName@@XZ
    DName getTemplateTypeArgument();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getThisType@UnDecorator@@AEAA?AVDName@@XZ
    DName getThisType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getThrowTypes@UnDecorator@@AEAA?AVDName@@XZ
    DName getThrowTypes();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getTypeEncoding@UnDecorator@@AEAAHXZ
    int getTypeEncoding();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getUnionObject@UnDecorator@@AEAA?AVDName@@XZ
    DName getUnionObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getVCallThunkType@UnDecorator@@AEAA?AVDName@@XZ
    DName getVCallThunkType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getValueObject@UnDecorator@@AEAA?AVDName@@XZ
    DName getValueObject();
    // Category: Method | Source: PDB Internal
    // Symbol: ?getVdispMapType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getVdispMapType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getVfTableType@UnDecorator@@AEAA?AVDName@@AEBV2@@Z
    DName getVfTableType(DName const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?getZName@UnDecorator@@AEAA?AVDName@@_N0@Z
    DName getZName(bool, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?get_current_character_and_increment_buffer@UnDecorator@@AEAADXZ
    char get_current_character_and_increment_buffer();
    // Category: Method | Source: PDB Internal
    // Symbol: ?increment_buffer@UnDecorator@@AEAA_N_K@Z
    bool increment_buffer(uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?parseDecoratedName@UnDecorator@@AEAA?AVDName@@XZ
    DName parseDecoratedName();
};
