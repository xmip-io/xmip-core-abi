namespace Xmip.Module;

/// <summary>
/// A compiled unit: a function a Module provides, which a configuration's
/// step entry calls with its settings (<c>doc/terminology.md</c>, Compiled
/// unit; ADR-0066, amendment 2026-10-22). A library holds one, exported with
/// <see cref="Export.Unit"/>.
/// </summary>
/// <remarks>
/// Derived through the capability's own class, <see cref="PromoteUnit"/> or
/// one of <see cref="ContentUnit"/>'s, which says what the unit can be called
/// as and at which stages (ADR-0075). Those classes are this assembly's alone, so the
/// hierarchy is closed.
/// </remarks>
public closed class Unit
{
    /// <summary>Its name, as a step entry's <c>unit</c> names it. Never read
    /// for meaning: what the unit is called as is its capability.</summary>
    public abstract string Name { get; }

    /// <summary>What a step entry may give it, in declared order, written
    /// into its Module's manifest.</summary>
    public virtual IReadOnlyList<UnitSetting> Settings => [];

    /// <summary>What it can be called as, by the manifest's word.</summary>
    internal abstract string Capability { get; }

    /// <summary>The stages it serves, by the message path's words.</summary>
    internal abstract IReadOnlyList<string> Stages { get; }

    /// <summary>The step its capability's own <c>Open</c> answers.</summary>
    internal abstract object Opened(StepSettings settings);
}
