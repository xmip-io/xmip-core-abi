namespace Xmip.Abi.Operate;

/// <summary>
/// A sentence about a scope <c>xmip_sentence_v1</c> says: the header's
/// <c>XMIP_SENTENCE_*</c> (section 28.3).
/// </summary>
public enum Sentence
{
    /// <summary><c>XMIP_SENTENCE_NOTHING_AT</c>.</summary>
    NothingAt = 0,

    /// <summary><c>XMIP_SENTENCE_NOTHING_BENEATH</c>.</summary>
    NothingBeneath = 1,

    /// <summary><c>XMIP_SENTENCE_NOTHING_MEASURED</c>.</summary>
    NothingMeasured = 2,
}
