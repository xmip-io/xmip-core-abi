using System.Runtime.InteropServices.Marshalling;

namespace Xmip.Abi.Module;

/// <summary>
/// A list of .NET text crossing the C ABI as <c>const XmipStr *</c> and its
/// length: an Event's properties, a query's pairs, a document's problems.
/// Each item is a borrow valid for the call, as section 2 of
/// <c>xmip_module.h</c> says; the length is the declaration's own parameter.
/// </summary>
/// <remarks>
/// <see cref="XmipStrListFromStrings"/> does the work;
/// <see cref="XmipStrMarshaller"/> is one string's.
/// </remarks>
[CustomMarshaller(
    typeof(ReadOnlySpan<string>),
    MarshalMode.ManagedToUnmanagedIn,
    typeof(XmipStrListFromStrings))]
public static class XmipStrListMarshaller
{
}
