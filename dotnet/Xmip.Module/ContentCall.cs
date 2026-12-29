using System.Diagnostics.CodeAnalysis;
using Xmip.Abi.Module;

namespace Xmip.Module;

/// <summary>
/// One Message through a <see cref="ContentStep"/>: the context it is asked
/// of, where the content made goes, and where the Message is refused
/// (<c>xmip_module.h</c> section 15). Good for one call to
/// <see cref="ContentStep.Apply"/> alone.
/// </summary>
/// <remarks>
/// The first refusal stands, the unit's or the node's: from then on nothing
/// is handed on, and the node is answered it when the call returns.
/// </remarks>
public sealed class ContentCall : IDisposable
{
    private readonly OutputStream _output;
    private XmipContentContext* _context;
    private XmipContentSink* _sink;
    private XmipStatus _status = XmipStatus.Ok;
    private string? _why;

    internal ContentCall(XmipContentContext* context, XmipContentSink* sink)
    {
        _context = context;
        _sink = sink;
        _output = new OutputStream(this);
    }

    /// <summary>The content made, written front to back as it is made; it may
    /// be larger than memory.</summary>
    public Stream Output => _output;

    /// <summary>Whether the Message is refused, by <see cref="Refuse"/> or by
    /// the node's answer to what was written: what is written now is not
    /// handed on.</summary>
    public bool IsRefused => _why is not null;

    /// <summary>The value of the context property
    /// <paramref name="property"/> as text; null where the Message has
    /// none.</summary>
    public string? Value(string property)
    {
        ArgumentNullException.ThrowIfNull(property);

        XmipContentContext* context = _context;

        if (context is null)
        {
            return null;
        }

        Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];
        // Scoped: it holds the stack buffer, so it lives no longer than it.
        scoped XmipStrFromString name = default;
        name.FromManaged(property, buffer);

        try
        {
            // The context is the node's, valid for this call, and so is the
            // text it lends, copied here.
            unsafe
            {
                XmipStr value = default;
                int answer = context->Value(context->Ctx, name.ToUnmanaged(), &value);

                return answer == (int)XmipStatus.Ok ? value.Read() : null;
            }
        }
        finally
        {
            name.Free();
        }
    }

    /// <summary>The end of a Message a <see cref="DebatchUnit"/> splits off:
    /// what was written since the last is its content.</summary>
    public void EndMessage()
    {
        if (!Taking())
        {
            return;
        }

        int answer;

        unsafe
        {
            answer = _sink->Part(_sink->Ctx);
        }

        Answered(answer);
    }

    /// <summary>
    /// Refuse the Message: its content is not what the unit reads. The node
    /// is answered <c>XMIP_E_MALFORMED</c> and reads <paramref name="why"/> as
    /// the unit's last error. A Message refused once stays refused, for its
    /// first reason.
    /// </summary>
    /// <param name="why">Why, in one sentence that names none of the
    /// content.</param>
    public void Refuse(string why)
    {
        ArgumentNullException.ThrowIfNull(why);

        Refused(XmipStatus.Malformed, why);
    }

    /// <summary>Good for nothing further: the call it was handed to has
    /// returned.</summary>
    public void Dispose()
    {
        _context = null;
        _sink = null;
        _output.Dispose();
    }

    /// <summary>The refusal the node is answered, where the Message was
    /// refused.</summary>
    internal bool TryGetRefusal(out XmipStatus status, [NotNullWhen(true)] out string? why)
    {
        status = _status;
        why = _why;

        return why is not null;
    }

    private void Write(ReadOnlySpan<byte> bytes)
    {
        if (!Taking() || bytes.IsEmpty)
        {
            return;
        }

        int answer;

        // The sink is the node's, valid for this call; the bytes are pinned.
        unsafe
        {
            fixed (byte* from = bytes)
            {
                answer = _sink->Write(_sink->Ctx, new XmipSlice(from, (nuint)bytes.Length));
            }
        }

        Answered(answer);
    }

    // Whether anything is handed on: never after the call returned, a defect
    // of the unit's, and not once the Message is refused.
    private bool Taking()
    {
        return _sink is null
            ? throw new InvalidOperationException(
                "content is written during the Apply call it is made in, never after")
            : !IsRefused;
    }

    private void Answered(int answer)
    {
        if (answer != (int)XmipStatus.Ok)
        {
            Refused((XmipStatus)answer, "the node took no more of what the unit wrote");
        }
    }

    private void Refused(XmipStatus status, string why)
    {
        if (_why is null)
        {
            _status = status;
            _why = why;
        }
    }

    /// <summary>The node's sink as a write-only stream.</summary>
    private sealed class OutputStream(ContentCall call) : Stream
    {
        public override bool CanRead => false;

        public override bool CanSeek => false;

        public override bool CanWrite => true;

        public override long Length => throw new NotSupportedException();

        public override long Position
        {
            get => throw new NotSupportedException();
            set => throw new NotSupportedException();
        }

        public override void Write(byte[] buffer, int offset, int count)
        {
            call.Write(buffer.AsSpan(offset, count));
        }

        public override void Write(ReadOnlySpan<byte> buffer)
        {
            call.Write(buffer);
        }

        public override void Flush()
        {
        }

        public override int Read(byte[] buffer, int offset, int count)
        {
            throw new NotSupportedException();
        }

        public override long Seek(long offset, SeekOrigin origin)
        {
            throw new NotSupportedException();
        }

        public override void SetLength(long value)
        {
            throw new NotSupportedException();
        }
    }
}
