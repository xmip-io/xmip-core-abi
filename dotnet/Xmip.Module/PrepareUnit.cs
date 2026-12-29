namespace Xmip.Module;

/// <summary>
/// A Preparation Step's unit: a decoder on receive, an encoder on send, told
/// apart by the stage the step is opened at. It is called before a Message
/// has a context, so <see cref="ContentCall.Value"/> finds nothing.
/// </summary>
public abstract class PrepareUnit : ContentUnit
{
    /// <inheritdoc/>
    internal sealed override string Capability => "prepare";

    /// <inheritdoc/>
    internal sealed override IReadOnlyList<string> Stages => ["receive", "process", "send"];
}
