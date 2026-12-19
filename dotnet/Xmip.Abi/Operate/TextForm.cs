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

    /// <summary><c>XMIP_TEXT_RATE</c>: a count per second, displayed with
    /// its calculated time unit, milliseconds through years. A counted word
    /// followed by a colon prefixes the number to include its quantity.</summary>
    Rate = 2,

    /// <summary>Payload bytes in decimal size units.</summary>
    ByteSize = 3,

    /// <summary>Payload bytes per second with calculated size and time units.</summary>
    ByteRate = 4,
}
