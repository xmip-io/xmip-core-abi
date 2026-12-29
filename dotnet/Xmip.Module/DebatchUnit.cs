namespace Xmip.Module;

/// <summary>
/// A Debatch's unit, a disassembler: one Message split into many, each
/// ended by <see cref="ContentCall.EndMessage"/>, the last one too.
/// </summary>
public abstract class DebatchUnit : ContentUnit
{
    /// <inheritdoc/>
    internal sealed override string Capability => "debatch";

    /// <inheritdoc/>
    internal sealed override IReadOnlyList<string> Stages => ["receive", "process"];
}
