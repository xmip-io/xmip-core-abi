namespace Xmip.Module;

/// <summary>
/// One opened step of a <see cref="PromoteUnit"/>: what it promotes from a
/// Message's content. A node calls it from any thread, many at once, so it
/// keeps nothing between Messages. Disposed, where it is
/// <see cref="IDisposable"/>, when the node lets the step go.
/// </summary>
public abstract class Promotion
{
    /// <summary>
    /// Read the Message's content and hand each value found to
    /// <paramref name="promoted"/>, under the context property it is promoted
    /// into. A value not found is not handed on. Content that is not what the
    /// unit reads is refused through <see cref="Promoted.Refuse"/>, never by
    /// a throw: what a unit throws is its defect.
    /// </summary>
    /// <param name="content">The content, read once, front to back; it may
    /// be larger than memory.</param>
    /// <param name="promoted">Where each value goes, and where the Message is
    /// refused; good for this call alone.</param>
    public abstract void Promote(Stream content, Promoted promoted);
}
