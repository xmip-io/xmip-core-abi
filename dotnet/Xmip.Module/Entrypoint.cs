using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using Xmip.Abi.Module;

namespace Xmip.Module;

/// <summary>
/// The module boundary as a .NET unit meets it: the one exported symbol,
/// <c>xmip_create_module_v1</c> (<c>xmip_module.h</c> section 7), and the
/// functions of the table it fills, sections 8, 14 and 15. NativeAOT exports
/// the symbol from this assembly into the module's library
/// (<c>UnmanagedEntryPointsAssembly</c>, <c>build/Xmip.Module.targets</c>),
/// so a node opens a .NET module exactly as it opens a Rust one.
/// </summary>
/// <remarks>
/// Nothing unwinds across the boundary (specification section 6): every
/// function answers as a status what was thrown in it — a step's settings
/// refused as the refusal it is, anything else as the unit's defect, and a
/// failure of this code itself as <c>PANIC</c> — so each catches every
/// exception (CA1031, answered per site). A Message refused is no exception:
/// the unit says so through <see cref="Promoted.Refuse"/>, and the node's
/// own refusal of a value comes back as a result. Each is unsafe: its
/// pointers are the node's, valid as the header says.
/// </remarks>
internal static class Entrypoint
{
    private const int Ok = (int)XmipStatus.Ok;

    [UnmanagedCallersOnly(EntryPoint = ModuleAbi.Entrypoint, CallConvs = [typeof(CallConvCdecl)])]
    internal static unsafe int Create(XmipHost* host, XmipModuleHandle* handle)
    {
        unsafe
        {
            try
            {
                if (host is null || handle is null)
                {
                    return (int)XmipStatus.Invalid;
                }

                if (host->AbiVersion != ModuleAbi.AbiVersion)
                {
                    return (int)XmipStatus.Unsupported;
                }

                if (Export.Exported is not { } unit)
                {
                    return (int)XmipStatus.NotFound;
                }

                *handle = Serving(unit);

                return Ok;
            }
#pragma warning disable CA1031 // Nothing unwinds into the node: a failure here is its PANIC.
            catch (Exception)
#pragma warning restore CA1031
            {
                return (int)XmipStatus.Panic;
            }
        }
    }

    /// <summary>An instance serving <paramref name="unit"/> through the table
    /// its capability names.</summary>
    internal static unsafe XmipModuleHandle Serving(Unit unit)
    {
        unsafe
        {
            XmipVtableHeader header = new()
            {
                TraitMajor = 1,
                TraitMinor = 0,
                Configure = &Configure,
                Start = &Lifecycle,
                Stop = &Lifecycle,
            };

#pragma warning disable CA2000 // The node owns the instance now, and lets it go through Destroy.
            ModuleState state = unit is PromoteUnit
                ? ModuleState.Of(unit, new XmipPromoteVtable
                {
                    Header = header,
                    Open = &Open,
                    Release = &Release,
                    Promote = &Promote,
                })
                : ModuleState.Of(unit, new XmipContentVtable
                {
                    Header = header,
                    Open = &Open,
                    Release = &Release,
                    Apply = &Apply,
                });
#pragma warning restore CA2000

            return state.Handle(&LastError, &Destroy);
        }
    }

    /// <summary>A unit takes no module configuration of its own; keys it does
    /// not know are tolerated (conformance rule 7).</summary>
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Configure(void* state, XmipStr toml)
    {
        return Ok;
    }

    /// <summary><c>start</c> and <c>stop</c>: a unit holds nothing that
    /// starts.</summary>
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Lifecycle(void* state)
    {
        return Ok;
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe XmipStr LastError(void* state)
    {
        unsafe
        {
            try
            {
                return ModuleState.From(state).LastError;
            }
#pragma warning disable CA1031 // Nothing unwinds into the node: no error to lend is the empty one.
            catch (Exception)
#pragma warning restore CA1031
            {
                return default;
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Destroy(void* state)
    {
        unsafe
        {
            try
            {
                ModuleState.From(state).Dispose();
            }
#pragma warning disable CA1031 // Nothing unwinds into the node, which is letting the instance go.
            catch (Exception)
#pragma warning restore CA1031
            {
                // Nothing is left to tell: the node is letting the instance go.
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Open(void* state, XmipStr stage, XmipStr settings, void** step)
    {
        unsafe
        {
            ModuleState? module = null;

            try
            {
                module = ModuleState.From(state);

                if (step is null)
                {
                    return (int)XmipStatus.Invalid;
                }

                // The settings are read where the node lent them, never
                // decoded to text first.
                StepSettings read = StepSettings.Read(stage.Read(), settings.Bytes);
                object opened = module.Unit.Opened(read);

                *step = (void*)GCHandle<object>.ToIntPtr(new GCHandle<object>(opened));

                return Ok;
            }
            catch (RefusedException refused)
            {
                return Failed(module, XmipStatus.Contract, refused.Message);
            }
#pragma warning disable CA1031 // Nothing unwinds into the node: the unit's defect is INTERNAL.
            catch (Exception defect)
#pragma warning restore CA1031
            {
                return Failed(module, XmipStatus.Internal, defect.Message);
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Release(void* state, void* step)
    {
        unsafe
        {
            try
            {
                // Freed however the step's own disposal ends.
                using GCHandle<object> held = GCHandle<object>.FromIntPtr((nint)step);

                (held.Target as IDisposable)?.Dispose();
            }
#pragma warning disable CA1031 // Nothing unwinds into the node, which is letting the step go.
            catch (Exception)
#pragma warning restore CA1031
            {
                // A step that will not let go is let go of all the same.
            }
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Promote(
        void* state,
        void* step,
        XmipReader* content,
        XmipPromotionSink* sink)
    {
        unsafe
        {
            ModuleState? module = null;

            try
            {
                module = ModuleState.From(state);

                if (step is null || content is null || sink is null)
                {
                    return (int)XmipStatus.Invalid;
                }

                Promotion promotion = (Promotion)GCHandle<object>.FromIntPtr((nint)step).Target;

                return Promoting(module, promotion, content, sink);
            }
#pragma warning disable CA1031 // Nothing unwinds into the node: a failure here is INTERNAL.
            catch (Exception defect)
#pragma warning restore CA1031
            {
                return Failed(module, XmipStatus.Internal, defect.Message);
            }
        }
    }

    // One Message through the step. The first answer stands: a refusal the
    // unit or the node made, then the node's reader failing under the unit,
    // then anything else the unit threw, its defect.
    private static int Promoting(
        ModuleState module,
        Promotion promotion,
        XmipReader* content,
        XmipPromotionSink* sink)
    {
        Promoted promoted = new(sink);
        using ContentStream stream = new(content);

        try
        {
            promotion.Promote(stream, promoted);
        }
#pragma warning disable CA1031 // Nothing unwinds into the node: what the unit threw is answered.
        catch (Exception defect)
#pragma warning restore CA1031
        {
            return promoted.TryGetRefusal(out XmipStatus refused, out string? why)
                ? Failed(module, refused, why)
                : stream.Failure is { } failure
                    ? Failed(module, failure, ContentStream.Unread)
                    : Failed(module, XmipStatus.Internal, defect.Message);
        }
        finally
        {
            promoted.Close();
        }

        return promoted.TryGetRefusal(out XmipStatus status, out string? said)
            ? Failed(module, status, said)
            : Ok;
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Apply(
        void* state,
        void* step,
        XmipContentContext* context,
        XmipReader* content,
        XmipContentSink* sink)
    {
        unsafe
        {
            ModuleState? module = null;

            try
            {
                module = ModuleState.From(state);

                if (step is null || content is null || sink is null)
                {
                    return (int)XmipStatus.Invalid;
                }

                ContentStep opened = (ContentStep)GCHandle<object>.FromIntPtr((nint)step).Target;

                using ContentCall call = new(context, sink);

                return Applying(module, opened, call, content);
            }
#pragma warning disable CA1031 // Nothing unwinds into the node: a failure here is INTERNAL.
            catch (Exception defect)
#pragma warning restore CA1031
            {
                return Failed(module, XmipStatus.Internal, defect.Message);
            }
        }
    }

    // One Message through a step that writes content, answered in the order
    // Promoting answers.
    private static int Applying(
        ModuleState module,
        ContentStep step,
        ContentCall call,
        XmipReader* content)
    {
        using ContentStream stream = new(content);

        try
        {
            step.Apply(stream, call);
        }
#pragma warning disable CA1031 // Nothing unwinds into the node: what the unit threw is answered.
        catch (Exception defect)
#pragma warning restore CA1031
        {
            return call.TryGetRefusal(out XmipStatus refused, out string? why)
                ? Failed(module, refused, why)
                : stream.Failure is { } failure
                    ? Failed(module, failure, ContentStream.Unread)
                    : Failed(module, XmipStatus.Internal, defect.Message);
        }

        return call.TryGetRefusal(out XmipStatus status, out string? said)
            ? Failed(module, status, said)
            : Ok;
    }

    private static int Failed(ModuleState? module, XmipStatus status, string why)
    {
        try
        {
            module?.Fail(why);
        }
#pragma warning disable CA1031 // Nothing unwinds into the node: a failure to record is PANIC.
        catch (Exception)
#pragma warning restore CA1031
        {
            return (int)XmipStatus.Panic;
        }

        return (int)status;
    }
}
