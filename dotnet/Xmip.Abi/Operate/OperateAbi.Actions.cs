namespace Xmip.Abi.Operate;

// Section 30's symbols: what the type of an object does (ADR-0052, amendment
// 2026-12-09). An action belongs to the type of an object; the type
// implements the trait that declares its actions. Each is declared once, in
// Rust, and crosses as a typed identifier, never a name.
public static partial class OperateAbi
{
    /// <summary>Every type Xmip declares and its actions, as JSON: the
    /// descriptor every surface draws its action bar from.</summary>
    public const string ActionTypesEntrypoint = "xmip_action_types_v1";

    /// <summary>What an operator sees before confirming an action on
    /// objects: per object whether it applies and why not.</summary>
    public const string ActionPreviewEntrypoint = "xmip_action_preview_v1";

    /// <summary>Where a module's types begin: 1 to 0x7FFF are Xmip's.</summary>
    public const ushort ModuleTypes = 0x8000;

    /// <summary><c>XMIP_ACTION_KIND_*</c>, closed.</summary>
    public static class ActionKind
    {
        /// <summary><c>XMIP_ACTION_KIND_ACT</c>: taken at the node that owns
        /// the object.</summary>
        public const int Act = 0;
        /// <summary><c>XMIP_ACTION_KIND_CONFIGURE</c>: a change to
        /// cluster.xmip.</summary>
        public const int Configure = 1;
        /// <summary><c>XMIP_ACTION_KIND_OUTSIDE</c>: done by the machine's
        /// owner (ADR-0034).</summary>
        public const int Outside = 2;
        /// <summary><c>XMIP_ACTION_KIND_NOT_YET_AVAILABLE</c>: declared,
        /// taken nowhere yet.</summary>
        public const int NotYetAvailable = 3;
    }

    /// <summary>The typed identifier of an action: its type's number in the
    /// high sixteen bits, the action's number on it in the low.</summary>
    public static uint ActionId(ushort type, ushort number)
    {
        return ((uint)type << 16) | number;
    }

    /// <summary>The number of the type an action's identifier names.</summary>
    public static ushort ActionType(uint action)
    {
        return (ushort)(action >> 16);
    }
}
