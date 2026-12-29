using System.Runtime.InteropServices;

namespace Xmip.Abi.Module;

/// <summary>
/// What a unit that writes content asks the Message's context through.
/// <c>XmipContentContext</c>, section 15 of <c>xmip_module.h</c>: a
/// property's value as text, borrowed until <c>apply</c> returns, or
/// <c>XMIP_E_NOT_FOUND</c>.
/// </summary>
[StructLayout(LayoutKind.Sequential)]
public struct XmipContentContext
{
    /// <summary><c>ctx</c>, handed back to <see cref="Value"/>.</summary>
    public unsafe void* Ctx;

    /// <summary><c>value</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<void*, XmipStr, XmipStr*, int> Value;
}
