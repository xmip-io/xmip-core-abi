namespace Xmip.Module;

/// <summary>
/// The value a setting has where a step gives none, of a kind a Module's
/// manifest writes: text for text, an address, a secret, a choice and a
/// duration; a whole number for an integer; a boolean for a boolean.
/// Xmip's own fixed set, so a union: a value of any other kind does not
/// compile, where it used to be refused only when the manifest was written.
/// </summary>
#pragma warning disable CA1815 // never compared: a default is read by its case, written once
public readonly union SettingDefault(bool, long, int, string);
#pragma warning restore CA1815
