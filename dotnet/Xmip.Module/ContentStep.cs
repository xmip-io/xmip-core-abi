namespace Xmip.Module;

/// <summary>
/// One opened step of a <see cref="ContentUnit"/>. A node calls it from any
/// thread, many at once, so it keeps nothing between Messages. Disposed,
/// where it is <see cref="IDisposable"/>, when the node lets the step go.
/// </summary>
public abstract class ContentStep
{
    /// <summary>
    /// Read the Message's content and write what is made of it to
    /// <see cref="ContentCall.Output"/>. Content that is not what the unit
    /// reads is refused through <see cref="ContentCall.Refuse"/>, never by a
    /// throw: what a unit throws is its defect.
    /// </summary>
    /// <param name="content">The content, read once, front to back; it may
    /// be larger than memory.</param>
    /// <param name="call">Where the content made goes, the Message's context,
    /// and where the Message is refused; good for this call alone.</param>
    public abstract void Apply(Stream content, ContentCall call);
}
