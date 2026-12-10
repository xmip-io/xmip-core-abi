using Xmip.Abi.Operate;

namespace Xmip.Abi.Test;

/// <summary>
/// Section 30's symbols and numbers agree with <c>xmip_operate.h</c>: what
/// the type of an object does (ADR-0052, amendment 2026-12-09), and the act
/// exports that carry an action by its typed identifier.
/// </summary>
public sealed class OperateAbiActionsTest
{
    [Theory]
    [InlineData("XMIP_ACTION_TYPES_ENTRYPOINT", OperateAbi.ActionTypesEntrypoint)]
    [InlineData("XMIP_ACTION_PREVIEW_ENTRYPOINT", OperateAbi.ActionPreviewEntrypoint)]
    [InlineData("XMIP_SURFACE_ACT_ENTRYPOINT", OperateAbi.SurfaceActEntrypoint)]
    [InlineData("XMIP_REMOTE_ACT_ENTRYPOINT", OperateAbi.RemoteActEntrypoint)]
    [InlineData(
        "XMIP_EVENT_SUBSCRIPTION_ACT_ENTRYPOINT", OperateAbi.EventSubscriptionActEntrypoint)]
    public void NamesEachSymbolTheHeaderDeclares(string define, string symbol)
    {
        Assert.Equal(symbol, Header.Define("xmip_operate.h", define));
    }

    [Theory]
    [InlineData("XMIP_ACTION_KIND_ACT", ActionKind.Act)]
    [InlineData("XMIP_ACTION_KIND_CONFIGURE", ActionKind.Configure)]
    [InlineData("XMIP_ACTION_KIND_OUTSIDE", ActionKind.Outside)]
    [InlineData("XMIP_ACTION_KIND_NOT_YET_AVAILABLE", ActionKind.NotYetAvailable)]
    public void SaysEachKindAsTheHeaderDoes(string define, ActionKind kind)
    {
        Assert.Equal(Header.Define("xmip_operate.h", define), kind.ToString("D"));
    }

    [Fact]
    public void AnActionCrossesAsOneIntegerItsTypeHigh()
    {
        uint resume = OperateAbi.ActionId(2, 1);

        Assert.Equal(0x0002_0001u, resume);
        Assert.Equal((ushort)2, OperateAbi.ActionType(resume));
    }

    [Theory]
    [InlineData("XMIP_SURFACE_ACT_MESSAGE_ENTRYPOINT")]
    [InlineData("XMIP_ACT_WORD_ENTRYPOINT")]
    [InlineData("XMIP_ACT_RETRY")]
    public void KeepsNoActByNameAnyMore(string define)
    {
        Assert.DoesNotContain(define, Header.Text("xmip_operate.h"), StringComparison.Ordinal);
    }
}
