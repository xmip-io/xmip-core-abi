using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using Xmip.Abi.Module;

namespace Xmip.Abi.Test;

/// <summary>.NET text crosses as UTF-8 through <see cref="XmipStrMarshaller"/>
/// and reads back the same, as the generator drives it: encoded into the
/// buffer it gives the call, borrowed, then freed.</summary>
public sealed class XmipStrTest
{
    // Text beyond ASCII, and no cluster's name: the binding carries text,
    // whatever it names.
    private const string Text = "ReceiveLocation/orders — åäö";

    [Fact]
    public void TextReadsBackTheSame()
    {
        Assert.Equal(Text, Crossed(Text));
    }

    [Fact]
    public void TextLongerThanTheStackReadsBackTheSame()
    {
        string longer = string.Concat(Enumerable.Repeat(Text, 64));

        Assert.True(Encoding.UTF8.GetByteCount(longer) > XmipStrMarshaller.StackBytes);
        Assert.Equal(longer, Crossed(longer));
    }

    [Fact]
    public void EmptyAndNullTextAreTheEmptyBorrow()
    {
        // Section 2 of the header: ptr may be null only when len is 0, and a
        // reader treats the two the same.
        Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];

        foreach (string? empty in new[] { string.Empty, null })
        {
            scoped XmipStrFromString marshaller = default;
            marshaller.FromManaged(empty, buffer);
            XmipStr borrow = marshaller.ToUnmanaged();

            Assert.Equal((nuint)0, borrow.Len);

            // The empty borrow reads no byte.
            unsafe
            {
                Assert.Equal(string.Empty, borrow.Read());
            }

            marshaller.Free();
        }
    }

    [Fact]
    public void Utf8BytesCrossWhereTheyLie()
    {
        ReadOnlySpan<byte> bytes = "ReceiveLocation/orders"u8;
        XmipStrFromUtf8 marshaller = default;
        marshaller.FromManaged(bytes);
        XmipStr borrow = marshaller.ToUnmanaged();

        // A literal's bytes never move, so the borrow is read without a pin,
        // and it starts at the literal's own first byte: nothing was copied.
        unsafe
        {
            Assert.Equal(bytes, borrow.Bytes);
            Assert.True(Unsafe.AreSame(in MemoryMarshal.GetReference(bytes), in *borrow.Data));
        }

        marshaller.Free();
    }

    [Fact]
    public void AListCrossesAsOneBorrowPerItem()
    {
        string[] texts = ["name", "value — å", string.Empty];
        Span<byte> buffer = stackalloc byte[XmipStrListFromStrings.BufferSize];
        scoped XmipStrListFromStrings marshaller = default;
        marshaller.FromManaged(texts, buffer);

        // The array and its bytes are in the stack buffer, which lives here.
        unsafe
        {
            XmipStr* items = marshaller.ToUnmanaged();

            for (int index = 0; index < texts.Length; index++)
            {
                Assert.Equal(texts[index], items[index].Read());
            }
        }

        marshaller.Free();
    }

    // What a call through a [LibraryImport] does with a string: encode it
    // into the stack the generator gives, borrow it, free it.
    private static string Crossed(string text)
    {
        Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];
        scoped XmipStrFromString marshaller = default;
        marshaller.FromManaged(text, buffer);

        try
        {
            // Read before Free, while the borrow's bytes are there.
            unsafe
            {
                return marshaller.ToUnmanaged().Read();
            }
        }
        finally
        {
            marshaller.Free();
        }
    }
}
