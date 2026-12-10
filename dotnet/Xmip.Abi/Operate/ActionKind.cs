namespace Xmip.Abi.Operate;

/// <summary>
/// What an action is, closed: the header's <c>XMIP_ACTION_KIND_*</c>
/// (section 30; <c>action::ActionKind</c> in Rust). An action belongs to the
/// type of an object, and the type implements the trait that declares its
/// actions (ADR-0052, amendment 2026-12-09).
/// </summary>
public enum ActionKind
{
    /// <summary><c>XMIP_ACTION_KIND_ACT</c>: taken at the node that owns
    /// the object, through its door.</summary>
    Act = 0,

    /// <summary><c>XMIP_ACTION_KIND_CONFIGURE</c>: a change to
    /// cluster.xmip, signed and rolled out the usual way; never a patch of a
    /// running node.</summary>
    Configure = 1,

    /// <summary><c>XMIP_ACTION_KIND_OUTSIDE</c>: what changes what a machine
    /// trusts, its firewall rules included, done by the machine's owner
    /// (ADR-0034).</summary>
    Outside = 2,

    /// <summary><c>XMIP_ACTION_KIND_NOT_YET_AVAILABLE</c>: declared, so a
    /// surface shows it, and taken nowhere yet.</summary>
    NotYetAvailable = 3,
}
