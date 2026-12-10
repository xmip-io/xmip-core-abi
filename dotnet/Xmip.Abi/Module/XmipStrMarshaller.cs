using System.Runtime.InteropServices.Marshalling;

namespace Xmip.Abi.Module;

/// <summary>
/// .NET text crossing the C ABI as one <see cref="XmipStr"/>: section 2 of
/// <c>xmip_module.h</c>, a borrow valid for the call. The one way a
/// <c>[LibraryImport]</c> of either boundary hands the runtime a string; a
/// declaration names it once, by <c>StringMarshallingCustomType</c> or
/// <c>[MarshalUsing]</c>, and the generator writes the rest.
/// </summary>
/// <remarks>
/// A string or characters are encoded as UTF-8 into the buffer the generator
/// gives each call on the stack, and only text longer than it is allocated,
/// then freed when the call returns. Bytes already UTF-8 are pinned where
/// they lie and never copied. Nothing native may keep the pointer past the
/// call, as the header says. <see cref="XmipStrFromString"/>,
/// <see cref="XmipStrFromChars"/> and <see cref="XmipStrFromUtf8"/> do the
/// work, one managed form each.
/// </remarks>
[CustomMarshaller(
    typeof(string), MarshalMode.ManagedToUnmanagedIn, typeof(XmipStrFromString))]
[CustomMarshaller(
    typeof(ReadOnlySpan<char>), MarshalMode.ManagedToUnmanagedIn, typeof(XmipStrFromChars))]
[CustomMarshaller(
    typeof(ReadOnlySpan<byte>), MarshalMode.ManagedToUnmanagedIn, typeof(XmipStrFromUtf8))]
public static class XmipStrMarshaller
{
    /// <summary>The bytes encoded on the stack before text is allocated: a
    /// scope, a word or a name is far shorter.</summary>
    public const int StackBytes = 512;
}
