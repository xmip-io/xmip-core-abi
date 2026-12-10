namespace Xmip.Abi.Operate;

/// <summary>
/// What came of an act, as <c>xmip_act_outcome_v1</c> says it: the header's
/// <c>XMIP_ACTED_*</c> (section 28.3).
/// </summary>
public enum Acted
{
    /// <summary><c>XMIP_ACTED_TAKEN</c>.</summary>
    Taken = 0,

    /// <summary><c>XMIP_ACTED_ASKED</c>.</summary>
    Asked = 1,

    /// <summary><c>XMIP_ACTED_REFUSED</c>.</summary>
    Refused = 2,
}
