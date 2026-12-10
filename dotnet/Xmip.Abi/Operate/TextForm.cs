namespace Xmip.Abi.Operate;

/// <summary>
/// How <c>xmip_text_v1</c> writes a text as a surface shows it: the header's
/// <c>XMIP_TEXT_*</c> (section 28.3). Not named Text, which System.Text
/// already is.
/// </summary>
public enum TextForm
{
    /// <summary><c>XMIP_TEXT_VALUE</c>: the text, or a dash where it is
    /// blank.</summary>
    Value = 0,

    /// <summary><c>XMIP_TEXT_TO_THE_SECOND</c>: an RFC 3339 time without
    /// its fractional seconds.</summary>
    ToTheSecond = 1,
}
