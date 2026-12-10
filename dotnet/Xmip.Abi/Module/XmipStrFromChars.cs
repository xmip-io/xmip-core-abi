using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Xmip.Abi.Module;

/// <summary>
/// Characters as one <see cref="XmipStr"/>, encoded straight from the span
/// with no string made of them first. <see cref="XmipStrMarshaller"/> names
/// it for <see cref="ReadOnlySpan{T}"/> of <see cref="char"/>.
/// </summary>
public ref struct XmipStrFromChars
{
    private byte* _allocated;
    private XmipStr _value;

    /// <summary>The stack the generator gives each call.</summary>
    public static int BufferSize => XmipStrMarshaller.StackBytes;

    /// <summary>Encodes <paramref name="managed"/> into
    /// <paramref name="buffer"/>, or into memory of its own when it does not
    /// fit.</summary>
    /// <param name="managed">The characters.</param>
    /// <param name="buffer">The stack the generator gives the call.</param>
    public void FromManaged(ReadOnlySpan<char> managed, Span<byte> buffer)
    {
        int count = Encoding.UTF8.GetByteCount(managed);

        if (count > buffer.Length)
        {
            // Freed in Free, which the generator calls when the call returns.
            unsafe
            {
                _allocated = (byte*)NativeMemory.Alloc((nuint)count);
                buffer = new Span<byte>(_allocated, count);
            }
        }

        int written = Encoding.UTF8.GetBytes(managed, buffer);

        // The stack buffer lives as long as the generated call's frame, and
        // allocated memory until Free: either outlasts the call.
        unsafe
        {
            _value = written == 0
                ? default
                : new XmipStr(
                    (byte*)Unsafe.AsPointer(ref MemoryMarshal.GetReference(buffer)),
                    (nuint)written);
        }
    }

    /// <summary>The borrow to pass.</summary>
    public readonly XmipStr ToUnmanaged()
    {
        return _value;
    }

    /// <summary>Frees what did not fit on the stack.</summary>
    public readonly void Free()
    {
        // Null when everything fit, which NativeMemory.Free takes.
        unsafe
        {
            NativeMemory.Free(_allocated);
        }
    }
}
