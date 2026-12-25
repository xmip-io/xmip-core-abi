using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using Xmip.Abi.Module;
using Values = System.Collections.Generic.List<(
    string Property, Xmip.Abi.Module.XmipValueKind Kind, string Text)>;

namespace Xmip.Module.Test;

/// <summary>The table the entrypoint fills, driven as a node drives it
/// (<c>xmip_module.h</c> sections 7, 8 and 14).</summary>
public sealed class EntrypointTest
{
    public EntrypointTest()
    {
        Export.Unit(Measured.Exported);
    }

    [Fact]
    public void TheModuleSaysItIsAPromoteUnitAndPromotesThroughItsTable()
    {
        unsafe
        {
            XmipHost host = new() { AbiVersion = ModuleAbi.AbiVersion };
            XmipModuleHandle handle = default;
            delegate* unmanaged[Cdecl]<XmipHost*, XmipModuleHandle*, int> create =
                &Entrypoint.Create;

            Assert.Equal((int)XmipStatus.Ok, create(&host, &handle));
            Assert.Equal("promote", handle.Descriptor.Module.Read());
            Assert.Equal("Measured", handle.Descriptor.Standard.Read());
            Assert.Equal((1u, 0u), (handle.Descriptor.TraitMajor, handle.Descriptor.TraitMinor));

            XmipPromoteVtable* table = (XmipPromoteVtable*)handle.Vtable;

            Assert.Equal((int)XmipStatus.Ok, table->Header.Start(handle.State));

            void* step = Opened(handle, """{"property":"Order","limit":10}""", out int opened);

            Assert.Equal((int)XmipStatus.Ok, opened);

            Values values = Promoted(handle, step, "PO-4711", out int answer);

            Assert.Equal((int)XmipStatus.Ok, answer);
            Assert.Equal(
                [
                    ("Order", XmipValueKind.Number, "7"),
                    ("Text", XmipValueKind.String, "PO-4711"),
                    ("Empty", XmipValueKind.Bool, "false"),
                ],
                values);

            _ = Promoted(handle, step, "refuse", out int refused);

            Assert.Equal((int)XmipStatus.Malformed, refused);
            Assert.Equal("the content says refuse", handle.LastError(handle.State).Read());

            XmipModuleHandle shared = handle;
            XmipStr borrowed = handle.LastError(handle.State);
            Thread other = new(() =>
            {
                _ = Opened(shared, "{}", out _);
            });
            other.Start();
            other.Join();
            Assert.Equal("the content says refuse", handle.LastError(handle.State).Read());
            Assert.Equal("the content says refuse", borrowed.Read());

            table->Release(handle.State, step);

            _ = Opened(handle, """{"property":""}""", out int empty);

            Assert.Equal((int)XmipStatus.Contract, empty);
            Assert.Equal("the step's property is empty", handle.LastError(handle.State).Read());

            _ = Opened(handle, "{}", out int unread);

            Assert.Equal((int)XmipStatus.Contract, unread);
            Assert.Equal(
                "the step gives no setting 'property'",
                handle.LastError(handle.State).Read());

            Assert.Equal((int)XmipStatus.Ok, table->Header.Stop(handle.State));
            handle.Destroy(handle.State);
        }
    }

    [Fact]
    public void AHostOfAnotherVersionIsRefused()
    {
        unsafe
        {
            XmipHost host = new() { AbiVersion = ModuleAbi.AbiVersion + 1 };
            XmipModuleHandle handle = default;
            delegate* unmanaged[Cdecl]<XmipHost*, XmipModuleHandle*, int> create =
                &Entrypoint.Create;

            Assert.Equal((int)XmipStatus.Unsupported, create(&host, &handle));
            Assert.Equal((int)XmipStatus.Invalid, create(null, &handle));
        }
    }

    [Fact]
    public void AValueTheNodeRefusesIsItsAnswerAndNoValueFollowsIt()
    {
        unsafe
        {
            XmipModuleHandle handle = Created();
            void* step = Opened(handle, """{"property":"Order"}""", out _);

            Values values = Promoted(handle, step, "PO-4711", &Read, &TakeNoText, out int answer);

            Assert.Equal((int)XmipStatus.Contract, answer);
            Assert.Equal(
                "the node refused the value of 'Text'",
                handle.LastError(handle.State).Read());
            Assert.Equal([("Order", XmipValueKind.Number, "7")], values);

            ((XmipPromoteVtable*)handle.Vtable)->Release(handle.State, step);
            handle.Destroy(handle.State);
        }
    }

    [Fact]
    public void ContentTheNodeCannotReadIsAnsweredAsTheNodeSaid()
    {
        unsafe
        {
            XmipModuleHandle handle = Created();
            void* step = Opened(handle, """{"property":"Order"}""", out _);

            Values values = Promoted(handle, step, "PO-4711", &Unreadable, &Take, out int answer);

            Assert.Equal((int)XmipStatus.Io, answer);
            Assert.Equal(
                "the node's content could not be read",
                handle.LastError(handle.State).Read());
            Assert.Empty(values);

            ((XmipPromoteVtable*)handle.Vtable)->Release(handle.State, step);
            handle.Destroy(handle.State);
        }
    }

    private static unsafe XmipModuleHandle Created()
    {
        unsafe
        {
            XmipHost host = new() { AbiVersion = ModuleAbi.AbiVersion };
            XmipModuleHandle handle = default;
            delegate* unmanaged[Cdecl]<XmipHost*, XmipModuleHandle*, int> create =
                &Entrypoint.Create;

            Assert.Equal((int)XmipStatus.Ok, create(&host, &handle));

            return handle;
        }
    }

    // The stage and the settings crossed as a node lends them, through the
    // one marshaller: the literal where it lies, the settings encoded on the
    // stack.
    private static unsafe void* Opened(XmipModuleHandle handle, string settings, out int answer)
    {
        unsafe
        {
            XmipPromoteVtable* table = (XmipPromoteVtable*)handle.Vtable;
            Span<byte> buffer = stackalloc byte[XmipStrFromString.BufferSize];
            XmipStrFromUtf8 stage = default;
            scoped XmipStrFromString given = default;
            stage.FromManaged("receive"u8);
            given.FromManaged(settings, buffer);
            void* step = null;

            try
            {
                answer = table->Open(handle.State, stage.ToUnmanaged(), given.ToUnmanaged(), &step);
            }
            finally
            {
                given.Free();
                stage.Free();
            }

            return step;
        }
    }

    private static unsafe Values Promoted(
        XmipModuleHandle handle,
        void* step,
        string content,
        out int answer)
    {
        unsafe
        {
            return Promoted(handle, step, content, &Read, &Take, out answer);
        }
    }

    // The content read and the values taken by the functions given, as a
    // node's reader and sink.
    private static unsafe Values Promoted(
        XmipModuleHandle handle,
        void* step,
        string content,
        delegate* unmanaged[Cdecl]<void*, byte*, nuint, long> read,
        delegate* unmanaged[Cdecl]<void*, XmipStr, XmipValueKind, XmipSlice, int> take,
        out int answer)
    {
        unsafe
        {
            XmipPromoteVtable* table = (XmipPromoteVtable*)handle.Vtable;
            Source source = new(Encoding.UTF8.GetBytes(content));
            Values values = [];
            using GCHandle<Source> reading = new(source);
            using GCHandle<Values> taking = new(values);
            XmipReader reader = new()
            {
                Ctx = (void*)GCHandle<Source>.ToIntPtr(reading),
                Read = read,
            };
            XmipPromotionSink sink = new()
            {
                Ctx = (void*)GCHandle<Values>.ToIntPtr(taking),
                Promoted = take,
            };

            answer = table->Promote(handle.State, step, &reader, &sink);

            return values;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe long Read(void* ctx, byte* buffer, nuint length)
    {
        unsafe
        {
            Source source = GCHandle<Source>.FromIntPtr((nint)ctx).Target;

            return source.Into(new Span<byte>(buffer, (int)length));
        }
    }

    /// <summary>A reader whose node cannot read the content.</summary>
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe long Unreadable(void* ctx, byte* buffer, nuint length)
    {
        return (long)XmipStatus.Io;
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Take(void* ctx, XmipStr property, XmipValueKind kind, XmipSlice value)
    {
        unsafe
        {
            return Taken(ctx, property, kind, value);
        }
    }

    /// <summary>A sink whose node refuses the value of <c>Text</c>.</summary>
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int TakeNoText(
        void* ctx,
        XmipStr property,
        XmipValueKind kind,
        XmipSlice value)
    {
        unsafe
        {
            return property.Read() == "Text"
                ? (int)XmipStatus.Contract
                : Taken(ctx, property, kind, value);
        }
    }

    private static unsafe int Taken(
        void* ctx, XmipStr property, XmipValueKind kind, XmipSlice value)
    {
        unsafe
        {
            Values values = GCHandle<Values>.FromIntPtr((nint)ctx).Target;
            string text = Encoding.UTF8.GetString(value.Data, (int)value.Len);

            values.Add((property.Read(), kind, text));

            return (int)XmipStatus.Ok;
        }
    }

    /// <summary>Content handed a piece at a time, as a node's reader does.</summary>
    private sealed class Source(byte[] content)
    {
        private int _at;

        public long Into(Span<byte> buffer)
        {
            int count = Math.Min(buffer.Length, content.Length - _at);

            content.AsSpan(_at, count).CopyTo(buffer);
            _at += count;

            return count;
        }
    }
}
