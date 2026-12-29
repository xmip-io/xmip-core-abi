using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using Xmip.Abi.Module;

namespace Xmip.Module.Test;

/// <summary>A unit that writes content, driven through its table as a node
/// drives it (<c>xmip_module.h</c> section 15).</summary>
public sealed class ContentUnitTest
{
    [Fact]
    public void ADebatchReadsTheContentAndTheContextAndEndsEachMessage()
    {
        unsafe
        {
            XmipModuleHandle handle = Entrypoint.Serving(new Lines());

            Assert.Equal("debatch", handle.Descriptor.Module.Read());
            Assert.Equal("Lines", handle.Descriptor.Standard.Read());

            Assert.Equal((int)XmipStatus.Ok, Applied(handle, "a\nb", out string written));
            Assert.Equal("a for A|b for A|", written);

            Assert.Equal((int)XmipStatus.Malformed, Applied(handle, "refuse", out string nothing));
            Assert.Equal("", nothing);
            Assert.Equal("the content says refuse", handle.LastError(handle.State).Read());

            Assert.Equal((int)XmipStatus.Internal, Applied(handle, "throw", out _));
            Assert.Equal("the unit's defect", handle.LastError(handle.State).Read());
            handle.Destroy(handle.State);
        }
    }

    private static unsafe int Applied(XmipModuleHandle handle, string content, out string written)
    {
        unsafe
        {
            XmipContentVtable* table = (XmipContentVtable*)handle.Vtable;
            XmipStrFromUtf8 stage = default;
            XmipStrFromUtf8 settings = default;
            stage.FromManaged("receive"u8);
            settings.FromManaged("{}"u8);
            void* step = null;

            Assert.Equal(
                (int)XmipStatus.Ok,
                table->Open(handle.State, stage.ToUnmanaged(), settings.ToUnmanaged(), &step));

            StringBuilder made = new();
            using MemoryStream source = new(Encoding.UTF8.GetBytes(content));
            using GCHandle<MemoryStream> reading = new(source);
            using GCHandle<StringBuilder> taking = new(made);
            XmipReader reader = new()
            {
                Ctx = (void*)GCHandle<MemoryStream>.ToIntPtr(reading),
                Read = &Read,
            };
            XmipContentContext context = new() { Value = &Customer };
            XmipContentSink sink = new()
            {
                Ctx = (void*)GCHandle<StringBuilder>.ToIntPtr(taking),
                Write = &Write,
                Part = &Part,
            };
            int answer = table->Apply(handle.State, step, &context, &reader, &sink);

            table->Release(handle.State, step);
            stage.Free();
            settings.Free();
            written = made.ToString();

            return answer;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe long Read(void* ctx, byte* buffer, nuint length)
    {
        unsafe
        {
            MemoryStream source = GCHandle<MemoryStream>.FromIntPtr((nint)ctx).Target;

            return source.Read(new Span<byte>(buffer, (int)length));
        }
    }

    /// <summary>A context whose <c>Customer</c> is A and which has no other
    /// value.</summary>
    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Customer(void* ctx, XmipStr property, XmipStr* value)
    {
        unsafe
        {
            if (property.Read() != "Customer")
            {
                return (int)XmipStatus.NotFound;
            }

            // A literal's bytes lie in the program's own memory.
            *value = new XmipStr(
                (byte*)Unsafe.AsPointer(ref MemoryMarshal.GetReference("A"u8)), 1);

            return (int)XmipStatus.Ok;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Write(void* ctx, XmipSlice bytes)
    {
        unsafe
        {
            StringBuilder made = GCHandle<StringBuilder>.FromIntPtr((nint)ctx).Target;

            made.Append(Encoding.UTF8.GetString(bytes.Data, (int)bytes.Len));

            return (int)XmipStatus.Ok;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Part(void* ctx)
    {
        unsafe
        {
            GCHandle<StringBuilder>.FromIntPtr((nint)ctx).Target.Append('|');

            return (int)XmipStatus.Ok;
        }
    }

    /// <summary>A Message for each line, its customer written after it.</summary>
    private sealed class Lines : DebatchUnit
    {
        public override string Name => "Lines";

        public override ContentStep Open(StepSettings settings)
        {
            return new Splitting();
        }
    }

    private sealed class Splitting : ContentStep
    {
        public override void Apply(Stream content, ContentCall call)
        {
            using StreamReader lines = new(content);

            while (lines.ReadLine() is { } line)
            {
                if (line == "refuse")
                {
                    call.Refuse("the content says refuse");

                    return;
                }

                if (line == "throw")
                {
                    throw new InvalidOperationException("the unit's defect");
                }

                call.Output.Write(Encoding.UTF8.GetBytes($"{line} for {call.Value("Customer")}"));
                call.EndMessage();
            }
        }
    }
}
