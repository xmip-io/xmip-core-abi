using System.Runtime.InteropServices;

namespace Xmip.Abi.Module;

/// <summary>
/// A unit that reads content and writes content: a Preparation Step's, a
/// Demotion's, a Transformation's or a Debatch's. <c>XmipContentVtable</c>,
/// section 15 of <c>xmip_module.h</c>: <c>open</c> a step entry once,
/// <c>apply</c> it to a Message's content, from any thread, <c>release</c>
/// the step.
/// </summary>
[StructLayout(LayoutKind.Sequential)]
public struct XmipContentVtable
{
    /// <summary><c>header</c>.</summary>
    public XmipVtableHeader Header;

    /// <summary><c>open</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<void*, XmipStr, XmipStr, void**, int> Open;

    /// <summary><c>release</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<void*, void*, void> Release;

    /// <summary><c>apply</c>.</summary>
    public unsafe delegate* unmanaged[Cdecl]<
        void*, void*, XmipContentContext*, XmipReader*, XmipContentSink*, int> Apply;
}
