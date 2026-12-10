using System.Diagnostics.CodeAnalysis;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Xmip.Abi.Module;

/// <summary>
/// Bytes already UTF-8 as one <see cref="XmipStr"/>: pinned for the call,
/// never copied. <see cref="XmipStrMarshaller"/> names it for
/// <see cref="ReadOnlySpan{T}"/> of <see cref="byte"/>.
/// </summary>
public ref struct XmipStrFromUtf8
{
    private ReadOnlySpan<byte> _bytes;

    /// <summary>Holds <paramref name="managed"/> for the call.</summary>
    /// <param name="managed">The UTF-8 bytes.</param>
    public void FromManaged(ReadOnlySpan<byte> managed)
    {
        _bytes = managed;
    }

    /// <summary>What the generator pins for the call.</summary>
    public readonly ref readonly byte GetPinnableReference()
    {
        // The span's own first byte, which the generator pins.
        unsafe
        {
            return ref MemoryMarshal.GetReference(_bytes);
        }
    }

    /// <summary>The borrow, over the bytes the generator pinned.</summary>
    public readonly XmipStr ToUnmanaged()
    {
        // Pinned by the generator through GetPinnableReference until the
        // call returns.
        unsafe
        {
            return _bytes.IsEmpty
                ? default
                : new XmipStr(
                    (byte*)Unsafe.AsPointer(ref MemoryMarshal.GetReference(_bytes)),
                    (nuint)_bytes.Length);
        }
    }

    /// <summary>Nothing to free: the bytes were pinned, never copied.</summary>
    [SuppressMessage(
        "Performance",
        "CA1822:Mark members as static",
        Justification = "A stateful marshaller's Free is an instance method (SYSLIB1057).")]
    public readonly void Free()
    {
    }
}
