using System.Diagnostics.CodeAnalysis;
using System.Text.Json;
using Xmip.Module;

namespace XmipModule1;

/// <summary>
/// A Promote unit: an order's number, read from a JSON Message's member,
/// promoted into the Message's context as <c>OrderNumber</c> at receive,
/// where a Subscription's filter and every step after read it.
/// </summary>
public sealed class OrderNumber : PromoteUnit
{
    /// <summary>The context property the number is promoted into.</summary>
    public const string Property = "OrderNumber";

    // A Message comes from outside the node: a member given twice is refused,
    // so no two readers can disagree over what the order said.
    private static readonly JsonDocumentOptions s_strict = new()
    {
        AllowDuplicateProperties = false,
    };

    /// <inheritdoc/>
    public override string Name => "OrderNumber";

    /// <inheritdoc/>
    public override IReadOnlyList<UnitSetting> Settings =>
    [
        new("member", SettingKind.Text, "The JSON member the order's number is read from.")
        {
            Default = "number",
        },
    ];

    /// <inheritdoc/>
    public override Promotion Open(StepSettings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);

        string member = settings.Text("member");

        // Once per step, when it opens: a step's settings are refused by a throw.
        return member.Length == 0
            ? throw new RefusedException("the step's member is empty")
            : new Reading(member);
    }

    /// <summary>
    /// Read the order's number in <paramref name="content"/>, a JSON object,
    /// under <paramref name="member"/>: none where it has no such member.
    /// </summary>
    /// <returns>Whether the content is one JSON value, each member given
    /// once; where it is not, <paramref name="refusal"/> says why.</returns>
    public static bool TryRead(
        Stream content,
        string member,
        out string? number,
        [NotNullWhen(false)] out string? refusal)
    {
        ArgumentNullException.ThrowIfNull(content);
        ArgumentNullException.ThrowIfNull(member);

        number = null;
        refusal = null;

        try
        {
            using JsonDocument order = JsonDocument.Parse(content, s_strict);

            if (order.RootElement.ValueKind == JsonValueKind.Object
                && order.RootElement.TryGetProperty(member, out JsonElement found)
                && found.ValueKind == JsonValueKind.String)
            {
                number = found.GetString();
            }

            return true;
        }
        catch (JsonException)
        {
            // .NET's JSON reader has no form that answers malformed text
            // without throwing; the throw stops here, a refusal from now on.
            refusal = "the content is not JSON, or gives a member twice";

            return false;
        }
    }

    /// <summary>One step: the member it reads, the same for every
    /// Message, so any thread may call it.</summary>
    private sealed class Reading(string member) : Promotion
    {
        public override void Promote(Stream content, Promoted promoted)
        {
            if (!TryRead(content, member, out string? number, out string? refusal))
            {
                // A refusal is a result: the node is answered it, nothing thrown.
                promoted.Refuse(refusal);
            }
            else if (number is not null)
            {
                promoted.Text(Property, number);
            }
        }
    }
}
