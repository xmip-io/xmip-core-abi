using System.Diagnostics.CodeAnalysis;
using System.Globalization;
using Xmip.Abi.Module;

namespace Xmip.Module;

/// <summary>
/// Where a <see cref="Promotion"/> hands each value it promotes, the node's
/// sink (<c>xmip_module.h</c> section 14), and where it refuses the Message:
/// good for one call to <see cref="Promotion.Promote"/> alone.
/// </summary>
/// <remarks>
/// A value is written as UTF-8 where it is handed, on the stack, and text
/// crosses as the ABI's one marshaller encodes it
/// (<see cref="XmipStrFromString"/>): nothing is allocated for a value that
/// fits. A refusal is a result, never an exception: the unit refuses the
/// content with <see cref="Refuse"/>, and the node may refuse a value it is
/// handed. From the first refusal on no value is handed, and the node is
/// answered that refusal when the call returns.
/// </remarks>
public sealed class Promoted
{
    // The most bytes a long or a double is written in, invariantly:
    // -9223372036854775808, and -1.7976931348623157E+308 with room to spare.
    private const int NumberBytes = 32;

    private XmipPromotionSink* _sink;
    private XmipStatus _status = XmipStatus.Ok;
    private string? _why;

    internal Promoted(XmipPromotionSink* sink)
    {
        _sink = sink;
    }

    /// <summary>Whether the Message is refused, by <see cref="Refuse"/> or by
    /// the node's answer to a value: a value handed now is not handed
    /// on.</summary>
    public bool IsRefused => _why is not null;

    /// <summary>
    /// Refuse the Message: its content is not what the unit reads. The node
    /// is answered <c>XMIP_E_MALFORMED</c> and reads <paramref name="why"/> as
    /// the unit's last error. A Message refused once stays refused, for its
    /// first reason.
    /// </summary>
    /// <param name="why">Why, in one sentence.</param>
    public void Refuse(string why)
    {
        ArgumentNullException.ThrowIfNull(why);

        Refused(XmipStatus.Malformed, why);
    }

    /// <summary>Text, under <paramref name="property"/>.</summary>
    public void Text(string property, string value)
    {
        ArgumentNullException.ThrowIfNull(value);

        if (!Taking(property))
        {
            return;
        }

        Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];
        // Scoped: it holds the stack buffer, so it lives no longer than it.
        scoped XmipStrFromString text = default;
        text.FromManaged(value, buffer);

        try
        {
            // In the buffer, or in the marshaller's own memory until Free.
            unsafe
            {
                Hand(property, XmipValueKind.String, text.ToUnmanaged().Bytes);
            }
        }
        finally
        {
            text.Free();
        }
    }

    /// <summary>A whole number, under <paramref name="property"/>.</summary>
    public void Number(string property, long value)
    {
        if (!Taking(property))
        {
            return;
        }

        Span<byte> written = stackalloc byte[NumberBytes];

        // Always room: the buffer holds the longest a long is written in.
        _ = value.TryFormat(written, out int length, provider: CultureInfo.InvariantCulture);
        Hand(property, XmipValueKind.Number, written[..length]);
    }

    /// <summary>A number, under <paramref name="property"/>.</summary>
    public void Number(string property, double value)
    {
        if (!Taking(property))
        {
            return;
        }

        Span<byte> written = stackalloc byte[NumberBytes];

        // Always room: the buffer holds the longest a double round-trips in.
        _ = value.TryFormat(written, out int length, "R", CultureInfo.InvariantCulture);
        Hand(property, XmipValueKind.Number, written[..length]);
    }

    /// <summary>A boolean, under <paramref name="property"/>.</summary>
    public void Boolean(string property, bool value)
    {
        if (Taking(property))
        {
            Hand(property, XmipValueKind.Bool, value ? "true"u8 : "false"u8);
        }
    }

    /// <summary>Bytes, under <paramref name="property"/>.</summary>
    public void Binary(string property, ReadOnlySpan<byte> value)
    {
        if (Taking(property))
        {
            Hand(property, XmipValueKind.Binary, value);
        }
    }

    /// <summary>Good for no further value: the call it was handed to has
    /// returned.</summary>
    internal void Close()
    {
        _sink = null;
    }

    /// <summary>The refusal the node is answered, where the Message was
    /// refused.</summary>
    internal bool TryGetRefusal(out XmipStatus status, [NotNullWhen(true)] out string? why)
    {
        status = _status;
        why = _why;

        return why is not null;
    }

    private void Refused(XmipStatus status, string why)
    {
        if (_why is null)
        {
            _status = status;
            _why = why;
        }
    }

    // Whether a value is handed on: never after the call returned, a defect
    // of the unit's, and not once the Message is refused.
    private bool Taking(string property)
    {
        ArgumentNullException.ThrowIfNull(property);

        return _sink is null
            ? throw new InvalidOperationException(
                "a value is handed during the Promote call it was given for, never after")
            : !IsRefused;
    }

    private void Hand(string property, XmipValueKind kind, ReadOnlySpan<byte> value)
    {
        XmipPromotionSink* sink = _sink;
        Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];
        scoped XmipStrFromString name = default;
        name.FromManaged(property, buffer);
        int answer;

        try
        {
            // The sink is the node's, valid for this call; the name lies in
            // the buffer or the marshaller's memory, and the value is pinned.
            unsafe
            {
                fixed (byte* bytes = value)
                {
                    answer = sink->Promoted(
                        sink->Ctx,
                        name.ToUnmanaged(),
                        kind,
                        new XmipSlice(bytes, (nuint)value.Length));
                }
            }
        }
        finally
        {
            name.Free();
        }

        if (answer != (int)XmipStatus.Ok)
        {
            Refused((XmipStatus)answer, $"the node refused the value of '{property}'");
        }
    }
}
