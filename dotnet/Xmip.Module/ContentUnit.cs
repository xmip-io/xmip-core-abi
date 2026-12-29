namespace Xmip.Module;

/// <summary>
/// A unit that reads a Message's content and writes the content it makes of
/// it (<c>xmip_module.h</c> section 15). Derived through the capability's
/// own class: <see cref="PrepareUnit"/>, <see cref="DemoteUnit"/>,
/// <see cref="TransformUnit"/> or <see cref="DebatchUnit"/>.
/// </summary>
public closed class ContentUnit : Unit
{
    /// <summary>
    /// Open the unit for one step entry: once, when the node opens the step,
    /// never per Message.
    /// </summary>
    /// <param name="settings">What the step entry gives, every default its
    /// declaration has filled in, and the stage it is called at.</param>
    /// <returns>The step opened, applied to every Message the entry is called
    /// for.</returns>
    /// <exception cref="RefusedException">The settings are not what the unit
    /// can work with; the message says why.</exception>
    public abstract ContentStep Open(StepSettings settings);

    /// <inheritdoc/>
    internal sealed override object Opened(StepSettings settings)
    {
        return Open(settings);
    }
}
