using System.Runtime.InteropServices;
using System.Text;
using Xmip.Abi.Module;

namespace Xmip.Module;

/// <summary>
/// One module instance, as the entrypoint created it: the unit, its table
/// and the strings its descriptor lends, in memory the node never frees —
/// no allocator is shared across the boundary (specification section 4) —
/// and the detail of its most recent failing call, lent until the next.
/// </summary>
internal sealed class ModuleState : IDisposable
{
    private GCHandle<ModuleState> _self;
    private readonly XmipStr _name;
    private readonly XmipStr _capability;
    private readonly void* _table;
    private readonly ThreadLocal<XmipStr> _errors = new(trackAllValues: true);

    private ModuleState(Unit unit, void* table)
    {
        Unit = unit;
        _name = Native(unit.Name);
        _capability = Native(unit.Capability);
        _table = table;

        // A typed handle is unsafe to take under the updated memory-safety
        // rules: the node holds it as a pointer until Dispose frees it.
        unsafe
        {
            _self = new GCHandle<ModuleState>(this);
        }
    }

    /// <summary>The unit it serves.</summary>
    internal Unit Unit { get; }

    /// <summary>What <c>last_error</c> lends: valid until the next failing
    /// call on this thread and instance.</summary>
    internal XmipStr LastError => _errors.Value;

    /// <summary>A new instance serving <paramref name="unit"/> through
    /// <paramref name="table"/>, the one its capability names.</summary>
    internal static ModuleState Of<TTable>(Unit unit, TTable table)
        where TTable : unmanaged
    {
        TTable* kept = (TTable*)NativeMemory.Alloc((nuint)sizeof(TTable));

        unsafe
        {
            *kept = table;
        }

        return new ModuleState(unit, kept);
    }

    /// <summary>The instance behind the <c>state</c> the node hands back.
    /// Unsafe: the caller promises <paramref name="state"/> is one this
    /// instance's handle gave and it is not yet destroyed.</summary>
    internal static unsafe ModuleState From(void* state)
    {
        unsafe
        {
            return GCHandle<ModuleState>.FromIntPtr((nint)state).Target;
        }
    }

    /// <summary>The handle the entrypoint fills (<c>xmip_module.h</c>
    /// section 7): the descriptor naming the trait and the unit, as a Work
    /// Process unit's does, and the module's own version.</summary>
    internal XmipModuleHandle Handle(
        delegate* unmanaged[Cdecl]<void*, XmipStr> lastError,
        delegate* unmanaged[Cdecl]<void*, void> destroy)
    {
        Version version = Unit.GetType().Assembly.GetName().Version ?? new Version(0, 0, 0);

        unsafe
        {
            return new XmipModuleHandle
            {
                Descriptor = new XmipModuleDescriptor
                {
                    AbiVersion = ModuleAbi.AbiVersion,
                    Provider = _name,
                    Module = _capability,
                    Standard = _name,
                    TraitMajor = 1,
                    TraitMinor = 0,
                    ModuleMajor = (uint)Math.Max(version.Major, 0),
                    ModuleMinor = (uint)Math.Max(version.Minor, 0),
                    ModulePatch = (uint)Math.Max(version.Build, 0),
                },
                State = (void*)GCHandle<ModuleState>.ToIntPtr(_self),
                Vtable = _table,
                LastError = lastError,
                Destroy = destroy,
            };
        }
    }

    /// <summary>Say why the call failing now failed; what was said before
    /// is let go.</summary>
    internal void Fail(string why)
    {
        XmipStr previous = _errors.Value;
        _errors.Value = Native(why);
        Free(previous);
    }

    /// <summary>Let everything go: the table, the strings, the instance.</summary>
    public void Dispose()
    {
        unsafe
        {
            NativeMemory.Free(_table);
            _self.Dispose();
        }

        Free(_name);
        Free(_capability);
        foreach (XmipStr error in _errors.Values)
        {
            Free(error);
        }

        _errors.Dispose();
    }

    // Encoded straight into memory of its own, which the node never frees:
    // no array is made of it first.
    private static XmipStr Native(string text)
    {
        int count = Encoding.UTF8.GetByteCount(text);
        byte* copy = (byte*)NativeMemory.Alloc((nuint)Math.Max(count, 1));

        unsafe
        {
            int written = Encoding.UTF8.GetBytes(text, new Span<byte>(copy, count));

            return new XmipStr(copy, (nuint)written);
        }
    }

    private static void Free(XmipStr text)
    {
        unsafe
        {
            NativeMemory.Free(text.Data);
        }
    }
}
