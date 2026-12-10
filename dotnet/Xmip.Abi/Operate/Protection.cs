namespace Xmip.Abi.Operate;

/// <summary>
/// How a listener's connections are protected (section 21): a parameter,
/// never a name — the owner, 2026-10-21, <i>technology and security should
/// not be in functions, parameters is ok</i>. The values are the header's
/// <c>XMIP_PROTECTION_*</c>.
/// </summary>
// CA1008: the header's XMIP_PROTECTION_* start at 1; the zero member comes
// with the header's, so the binding keeps mirroring it.
#pragma warning disable CA1008
public enum Protection
#pragma warning restore CA1008
{
    /// <summary><c>XMIP_PROTECTION_TLS</c>: <c>xmip-core-library-tls</c>,
    /// the one built.</summary>
    Tls = 1,
}
