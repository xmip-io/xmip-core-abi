using System.Text;
using Xmip.Module;

namespace XmipModule1.Test;

public sealed class OrderNumberTest
{
    [Fact]
    public void TheOrdersNumberIsReadFromItsMember()
    {
        using Stream order = Content("""{"number":"PO-4711","lines":3}""");

        Assert.True(OrderNumber.TryRead(order, "number", out string? number, out _));
        Assert.Equal("PO-4711", number);
    }

    [Fact]
    public void AnOrderWithoutTheMemberHasNoNumber()
    {
        using Stream order = Content("""{"reference":"PO-4711"}""");

        Assert.True(OrderNumber.TryRead(order, "number", out string? number, out _));
        Assert.Null(number);
    }

    [Fact]
    public void ContentThatIsNotJsonIsRefused()
    {
        using Stream order = Content("not json");

        Assert.False(OrderNumber.TryRead(order, "number", out _, out string? refusal));
        Assert.Equal("the content is not JSON, or gives a member twice", refusal);
    }

    [Fact]
    public void AnOrderGivingAMemberTwiceIsRefused()
    {
        using Stream order = Content("""{"number":"PO-4711","number":"PO-4712"}""");

        Assert.False(OrderNumber.TryRead(order, "number", out _, out string? refusal));
        Assert.Equal("the content is not JSON, or gives a member twice", refusal);
    }

    [Fact]
    public void AStepWithAnEmptyMemberIsRefused()
    {
        StepSettings settings = StepSettings.Read("receive", """{"member":""}""");

        Assert.Throws<RefusedException>(() => new OrderNumber().Open(settings));
    }

    private static StringStream Content(string json)
    {
        return new StringStream(json, Encoding.UTF8);
    }
}
