using System.Diagnostics.CodeAnalysis;
using System.Runtime.InteropServices;
using System.Text;

namespace Xmip.Abi.Module;

/// <summary>
/// A borrowed UTF-8 string. Section 2 of <c>xmip_module.h</c>: never owned by
/// the receiver, never null-terminated, valid only for the duration of the
/// call it was passed to unless the function documents otherwise.
/// </summary>
/// <remarks>
/// Shared by both boundaries. ADR-0027 clause 1: a string means the same thing
/// to a module author and to an operator surface, or it means nothing to
/// either. .NET text crosses into one through <see cref="XmipStrMarshaller"/>.
/// </remarks>
[StructLayout(LayoutKind.Sequential)]
public readonly struct XmipStr
{
    /// <summary>The first byte; <c>ptr</c> in the header. Null only when
    /// <see cref="Len"/> is 0. Unsafe: nothing says the bytes are still
    /// there.</summary>
    public readonly unsafe byte* Data;

    /// <summary>The length in bytes.</summary>
    public readonly nuint Len;

    /// <summary>A borrow of <paramref name="len"/> bytes at
    /// <paramref name="data"/>. Unsafe: the caller promises they are there
    /// for as long as the borrow is read.</summary>
    /// <param name="data">The first byte; <c>ptr</c> in the header.</param>
    /// <param name="len">The length in bytes.</param>
    [SuppressMessage(
        "Style",
        "IDE0290:Use primary constructor",
        Justification = "A primary constructor cannot be unsafe, and unsafe is this " +
            "constructor's promise: under C# 15's memory safety rules its caller vouches " +
            "for the bytes in an unsafe block.")]
    public unsafe XmipStr(byte* data, nuint len)
    {
        // The pointer is unsafe to touch even here: the member's unsafe is
        // the caller's promise, not a context for its body.
        unsafe
        {
            Data = data;
        }

        Len = len;
    }

    /// <summary>
    /// The bytes borrowed, read where they lie. The pointer stops being valid
    /// when the call that produced it returns, so nothing may hold onto the
    /// span. Unsafe: the caller promises the call has not returned.
    /// </summary>
    public unsafe ReadOnlySpan<byte> Bytes
    {
        get
        {
            unsafe
            {
                return Data is null || Len == 0
                    ? []
                    : new ReadOnlySpan<byte>(Data, checked((int)Len));
            }
        }
    }

    /// <summary>
    /// Copies out of the borrow. Unsafe: the caller promises the call that
    /// produced it has not returned.
    /// </summary>
    public unsafe string Read()
    {
        unsafe
        {
            return Encoding.UTF8.GetString(Bytes);
        }
    }
}
