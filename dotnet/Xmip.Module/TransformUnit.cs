namespace Xmip.Module;

/// <summary>
/// A Transformation's unit: a map from the content that comes to the content
/// that goes on.
/// </summary>
public abstract class TransformUnit : ContentUnit
{
    /// <inheritdoc/>
    internal sealed override string Capability => "transform";

    /// <inheritdoc/>
    internal sealed override IReadOnlyList<string> Stages => ["receive", "process", "send"];
}
