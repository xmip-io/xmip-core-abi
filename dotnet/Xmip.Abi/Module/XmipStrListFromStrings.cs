using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Xmip.Abi.Module;

/// <summary>
/// A list of strings as an array of <see cref="XmipStr"/>, the array and
/// every item's bytes laid out in one buffer: the stack the generator gives
/// each call when they fit, else memory of their own freed when the call
/// returns. <see cref="XmipStrListMarshaller"/> names it for
/// <see cref="ReadOnlySpan{T}"/> of <see cref="string"/>.
/// </summary>
public ref struct XmipStrListFromStrings
{
    private byte* _allocated;
    private XmipStr* _items;

    /// <summary>The stack the generator gives each call.</summary>
    public static int BufferSize => 1024;

    /// <summary>Lays <paramref name="managed"/> out: the array of borrows
    /// first, each item's UTF-8 after it.</summary>
    /// <param name="managed">The texts, in order.</param>
    /// <param name="buffer">The stack the generator gives the call.</param>
    public void FromManaged(ReadOnlySpan<string> managed, Span<byte> buffer)
    {
        int header = managed.Length * Unsafe.SizeOf<XmipStr>();
        int total = header;

        foreach (string text in managed)
        {
            total += Encoding.UTF8.GetByteCount(text);
        }

        if (total > buffer.Length)
        {
            // Freed in Free, which the generator calls when the call returns.
            unsafe
            {
                _allocated = (byte*)NativeMemory.Alloc((nuint)total);
                buffer = new Span<byte>(_allocated, total);
            }
        }

        // The buffer outlasts the call: the generated frame's stack, or
        // memory freed in Free. The array is aligned as the buffer is, and
        // the bytes follow it.
        unsafe
        {
            byte* start = (byte*)Unsafe.AsPointer(ref MemoryMarshal.GetReference(buffer));
            XmipStr* items = (XmipStr*)start;
            Span<byte> rest = buffer[header..];
            int at = header;

            for (int index = 0; index < managed.Length; index++)
            {
                int written = Encoding.UTF8.GetBytes(managed[index], rest);
                items[index] = written == 0 ? default : new XmipStr(start + at, (nuint)written);
                rest = rest[written..];
                at += written;
            }

            _items = managed.IsEmpty ? null : items;
        }
    }

    /// <summary>The first borrow of the array; null for an empty
    /// list.</summary>
    public readonly XmipStr* ToUnmanaged()
    {
        return _items;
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
