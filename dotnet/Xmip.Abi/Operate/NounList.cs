namespace Xmip.Abi.Operate;

/// <summary>
/// Which noun's list <c>xmip_list_query_v1</c> and
/// <c>xmip_list_columns_v1</c> choose and order: the header's
/// <c>XMIP_LIST_*</c> (section 28.3). Not named List, which
/// System.Collections.Generic already is.
/// </summary>
public enum NounList
{
    /// <summary><c>XMIP_LIST_SUBSCRIPTIONS</c>.</summary>
    Subscriptions = 0,

    /// <summary><c>XMIP_LIST_EVENT_SUBSCRIPTIONS</c>.</summary>
    EventSubscriptions = 1,

    /// <summary><c>XMIP_LIST_DEAD_MESSAGES</c>.</summary>
    DeadMessages = 2,

    /// <summary><c>XMIP_LIST_INSTANCES</c>.</summary>
    Instances = 3,
}
