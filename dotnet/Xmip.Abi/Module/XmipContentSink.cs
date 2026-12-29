using System.Runtime.InteropServices;

namespace Xmip.Abi.Module;

/// <summary>
/// Where a unit hands the content it writes. <c>XmipContentSink</c>, section
/// 15 of <c>xmip_module.h</c>: the next bytes, borrowed for that call, and
/// the end of a Message a Debatch splits off.
/// </summary>
[StructLayout(LayoutKind.Sequential)]
public struct XmipContentSink
{
    /// <summary><c>ctx</c>, handed back to each function.</summary>
    public unsafe void* Ctx;

    /// <summary><c>write</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<void*, XmipSlice, int> Write;

    /// <summary><c>part</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<void*, int> Part;
}
