// Windissect exhaustive candidate class surface for ucrtbase.dll.
// Experimental: declarations may contain unresolved PDB language ambiguities.
#pragma once

#include "windissect_forwards.h"
#include "windissect_vcalls.h"
#include "windissect_calls.h"
#include "windissect_abi.h"
#include "utilities/UnDecorator.h"
#include "utilities/DName.h"
#include "utilities/formatting_buffer.h"
#include "utilities/pcharNode.h"
#include "utilities/DNameStatusNode.h"
#include "utilities/charNode.h"
#include "utilities/pDNameNode.h"
#include "utilities/pairNode.h"
#include "utilities/Replicator.h"
#include "utilities/LocaleUpdate.h"
#include "utilities/scoped_global_state_reset.h"
#include "utilities/HeapManager.h"
#include "utilities/crt_deferred_errno_cache.h"
#include "utilities/crt_win32_buffer_internal_dynamic_resizing.h"
#include "utilities/crt_win32_buffer_public_dynamic_resizing.h"
#include "utilities/floating_point_value.h"
