using System.Runtime.InteropServices;

namespace Xmip.Abi.Operate;

/// <summary>Section 8's optional measurements in topology link-array order.</summary>
[StructLayout(LayoutKind.Sequential)]
public struct XmipLinkTraffic
{
    /// <summary>Volume and rate count actual Journeys.</summary>
    public byte Journeys;

    /// <summary>The payload byte count is measured.</summary>
    public byte HasBytes;

    /// <summary>An observation interval gives a payload byte rate.</summary>
    public byte HasRate;

    /// <summary>An observation interval gives a Journey rate.</summary>
    public byte HasJourneyRate;

    /// <summary>Volume and rate count Streams.</summary>
    public byte Streams;

    /// <summary>An observation interval gives a Stream rate.</summary>
    public byte HasStreamRate;

    /// <summary>Measured payload bytes.</summary>
    public ulong PayloadBytes;

    /// <summary>Measured payload bytes per second.</summary>
    public double PayloadRate;
}
