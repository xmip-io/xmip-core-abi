namespace Xmip.Abi.Module;

/// <summary>
/// A string as one <see cref="XmipStr"/>, encoded as
/// <see cref="XmipStrFromChars"/> encodes its characters; null crosses as
/// the empty borrow. <see cref="XmipStrMarshaller"/> names it for
/// <see cref="string"/>.
/// </summary>
public ref struct XmipStrFromString
{
    private XmipStrFromChars _chars;

    /// <summary>The stack the generator gives each call.</summary>
    public static int BufferSize => XmipStrMarshaller.StackBytes;

    /// <summary>Encodes <paramref name="managed"/> into
    /// <paramref name="buffer"/>, or into memory of its own when it does not
    /// fit.</summary>
    /// <param name="managed">The text.</param>
    /// <param name="buffer">The stack the generator gives the call.</param>
    public void FromManaged(string? managed, Span<byte> buffer)
    {
        _chars.FromManaged(managed, buffer);
    }

    /// <summary>The borrow to pass.</summary>
    public readonly XmipStr ToUnmanaged()
    {
        return _chars.ToUnmanaged();
    }

    /// <summary>Frees what did not fit on the stack.</summary>
    public readonly void Free()
    {
        _chars.Free();
    }
}
