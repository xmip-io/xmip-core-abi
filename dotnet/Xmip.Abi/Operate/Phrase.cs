namespace Xmip.Abi.Operate;

/// <summary>
/// A fixed phrase <c>xmip_phrase_v1</c> says: the header's
/// <c>XMIP_PHRASE_*</c> (section 28.3).
/// </summary>
public enum Phrase
{
    /// <summary><c>XMIP_PHRASE_NOTHING_RECORDED</c>.</summary>
    NothingRecorded = 0,

    /// <summary><c>XMIP_PHRASE_NO_AUDIT_DIRECTORY</c>.</summary>
    NoAuditDirectory = 1,

    /// <summary><c>XMIP_PHRASE_NO_WORK_PROCESS</c>.</summary>
    NoWorkProcess = 2,

    /// <summary><c>XMIP_PHRASE_UNCERTAIN_ACT</c>.</summary>
    UncertainAct = 3,
}
