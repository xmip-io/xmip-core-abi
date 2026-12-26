using System.Runtime.InteropServices;
using Xmip.Abi.Operate;

namespace Xmip.Abi.Test;

/// <summary>
/// Section 28.3's symbols, numbers and layouts agree with
/// <c>xmip_operate.h</c>: what a surface says and how it orders a list
/// (ADR-0052, amendment 2026-11-18).
/// </summary>
public sealed class OperateAbiWordsTest
{
    [Theory]
    [InlineData("XMIP_PHRASE_ENTRYPOINT", OperateAbi.PhraseEntrypoint)]
    [InlineData("XMIP_ACT_OUTCOME_ENTRYPOINT", OperateAbi.ActOutcomeEntrypoint)]
    [InlineData("XMIP_STATUS_MEANING_ENTRYPOINT", OperateAbi.StatusMeaningEntrypoint)]
    [InlineData("XMIP_BOUNDARIES_ENTRYPOINT", OperateAbi.BoundariesEntrypoint)]
    [InlineData("XMIP_SENTENCE_ENTRYPOINT", OperateAbi.SentenceEntrypoint)]
    [InlineData("XMIP_ACT_SAID_ENTRYPOINT", OperateAbi.ActSaidEntrypoint)]
    [InlineData("XMIP_AGE_ENTRYPOINT", OperateAbi.AgeEntrypoint)]
    [InlineData("XMIP_FIGURE_ENTRYPOINT", OperateAbi.FigureEntrypoint)]
    [InlineData("XMIP_FIGURES_LINE_ENTRYPOINT", OperateAbi.FiguresLineEntrypoint)]
    [InlineData("XMIP_PRESSURE_LINE_ENTRYPOINT", OperateAbi.PressureLineEntrypoint)]
    [InlineData("XMIP_TEXT_ENTRYPOINT", OperateAbi.TextEntrypoint)]
    [InlineData("XMIP_WHO_ENTRYPOINT", OperateAbi.WhoEntrypoint)]
    [InlineData("XMIP_VALIDATED_ENTRYPOINT", OperateAbi.ValidatedEntrypoint)]
    [InlineData("XMIP_RUN_SAID_ENTRYPOINT", OperateAbi.RunSaidEntrypoint)]
    [InlineData("XMIP_CAPABILITY_SAID_ENTRYPOINT", OperateAbi.CapabilitySaidEntrypoint)]
    [InlineData("XMIP_CLUSTER_SAID_ENTRYPOINT", OperateAbi.ClusterSaidEntrypoint)]
    [InlineData("XMIP_LIST_QUERY_ENTRYPOINT", OperateAbi.ListQueryEntrypoint)]
    [InlineData("XMIP_LIST_COLUMNS_ENTRYPOINT", OperateAbi.ListColumnsEntrypoint)]
    [InlineData("XMIP_LIST_WORDS_ENTRYPOINT", OperateAbi.ListWordsEntrypoint)]
    public void NamesEachSymbolTheHeaderDeclares(string define, string symbol)
    {
        Assert.Equal(symbol, Header.Define("xmip_operate.h", define));
    }

    [Theory]
    [InlineData("XMIP_PHRASE_NOTHING_RECORDED", Phrase.NothingRecorded)]
    [InlineData("XMIP_PHRASE_NO_AUDIT_DIRECTORY", Phrase.NoAuditDirectory)]
    [InlineData("XMIP_PHRASE_NO_WORK_PROCESS", Phrase.NoWorkProcess)]
    [InlineData("XMIP_PHRASE_UNCERTAIN_ACT", Phrase.UncertainAct)]
    [InlineData("XMIP_ACTED_TAKEN", Acted.Taken)]
    [InlineData("XMIP_ACTED_ASKED", Acted.Asked)]
    [InlineData("XMIP_ACTED_REFUSED", Acted.Refused)]
    [InlineData("XMIP_ACTED_UNCERTAIN", Acted.Uncertain)]
    [InlineData("XMIP_SENTENCE_NOTHING_AT", Sentence.NothingAt)]
    [InlineData("XMIP_SENTENCE_NOTHING_BENEATH", Sentence.NothingBeneath)]
    [InlineData("XMIP_SENTENCE_NOTHING_MEASURED", Sentence.NothingMeasured)]
    [InlineData("XMIP_TEXT_VALUE", TextForm.Value)]
    [InlineData("XMIP_TEXT_TO_THE_SECOND", TextForm.ToTheSecond)]
    [InlineData("XMIP_TEXT_RATE", TextForm.Rate)]
    [InlineData("XMIP_TEXT_BYTE_SIZE", TextForm.ByteSize)]
    [InlineData("XMIP_TEXT_BYTE_RATE", TextForm.ByteRate)]
    [InlineData("XMIP_LIST_SUBSCRIPTIONS", NounList.Subscriptions)]
    [InlineData("XMIP_LIST_EVENT_SUBSCRIPTIONS", NounList.EventSubscriptions)]
    [InlineData("XMIP_LIST_DEAD_MESSAGES", NounList.DeadMessages)]
    [InlineData("XMIP_LIST_INSTANCES", NounList.Instances)]
    [InlineData("XMIP_LIST_WORD_SUBSCRIPTION_SCOPE", ListWord.SubscriptionScope)]
    [InlineData("XMIP_LIST_WORD_DEAD_MESSAGE_SCOPE", ListWord.DeadMessageScope)]
    [InlineData("XMIP_LIST_WORD_EVENT_WHO", ListWord.EventWho)]
    [InlineData("XMIP_LIST_WORD_UNHEARD_LINE", ListWord.UnheardLine)]
    public void SaysEachNumberAsTheHeaderDoes(string define, Enum number)
    {
        Assert.Equal(Header.Define("xmip_operate.h", define), $"{number:D}");
    }

    [Fact]
    public void LaysEachStructOutAsTheHeaderDoes()
    {
        int text = Marshal.SizeOf<Module.XmipStr>();

        // A byte padded to eight, two strings, two bytes padded to eight.
        Assert.Equal(8 + (2 * text) + 8, Marshal.SizeOf<XmipStatusMeaning>());

        // A u32 padded to eight, two strings, a u32 padded to eight, a string.
        Assert.Equal(8 + (2 * text) + 8 + text, Marshal.SizeOf<XmipBoundaries>());
    }
}
