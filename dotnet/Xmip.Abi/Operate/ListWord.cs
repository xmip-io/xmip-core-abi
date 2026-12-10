namespace Xmip.Abi.Operate;

/// <summary>
/// A word a row of a noun's list shows, as <c>xmip_list_words_v1</c> says
/// it: the header's <c>XMIP_LIST_WORD_*</c> (section 28.3).
/// </summary>
public enum ListWord
{
    /// <summary><c>XMIP_LIST_WORD_SUBSCRIPTION_SCOPE</c>.</summary>
    SubscriptionScope = 0,

    /// <summary><c>XMIP_LIST_WORD_DEAD_MESSAGE_SCOPE</c>.</summary>
    DeadMessageScope = 1,

    /// <summary><c>XMIP_LIST_WORD_EVENT_WHO</c>.</summary>
    EventWho = 2,

    /// <summary><c>XMIP_LIST_WORD_UNHEARD_LINE</c>.</summary>
    UnheardLine = 3,
}
