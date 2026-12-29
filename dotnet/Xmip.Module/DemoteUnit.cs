namespace Xmip.Module;

/// <summary>
/// A Demotion's unit: values of the Message's context,
/// <see cref="ContentCall.Value"/>, written into its content.
/// </summary>
public abstract class DemoteUnit : ContentUnit
{
    /// <inheritdoc/>
    internal sealed override string Capability => "demote";

    /// <inheritdoc/>
    internal sealed override IReadOnlyList<string> Stages => ["receive", "process", "send"];
}
