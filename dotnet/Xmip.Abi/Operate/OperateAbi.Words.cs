namespace Xmip.Abi.Operate;

// Section 28.3's symbols: what a surface says and how it orders a list
// (ADR-0052, amendment 2026-11-18). The words are written once, in Rust;
// every .NET surface asks for them by these names and numbers.
public static partial class OperateAbi
{
    /// <summary>A fixed phrase, by <c>XMIP_PHRASE_*</c>.</summary>
    public const string PhraseEntrypoint = "xmip_phrase_v1";

    /// <summary>What came of an act whose export answered a status.</summary>
    public const string ActOutcomeEntrypoint = "xmip_act_outcome_v1";

    /// <summary>What a status code means.</summary>
    public const string StatusMeaningEntrypoint = "xmip_status_meaning_v1";

    /// <summary>The two boundaries this build speaks.</summary>
    public const string BoundariesEntrypoint = "xmip_boundaries_v1";

    /// <summary>A sentence about a scope, by <c>XMIP_SENTENCE_*</c>.</summary>
    public const string SentenceEntrypoint = "xmip_sentence_v1";

    /// <summary>An act's outcome and the node's words, as a person reads them.</summary>
    public const string ActSaidEntrypoint = "xmip_act_said_v1";

    /// <summary>How long ago a moment was.</summary>
    public const string AgeEntrypoint = "xmip_age_v1";

    /// <summary>A figure, or a dash for none.</summary>
    public const string FigureEntrypoint = "xmip_figure_v1";

    /// <summary>The six figures in one line.</summary>
    public const string FiguresLineEntrypoint = "xmip_figures_line_v1";

    /// <summary>The pressure on what a node bounds in one line, each figure
    /// published by its word (ADR-0076 clause 5).</summary>
    public const string PressureLineEntrypoint = "xmip_pressure_line_v1";

    /// <summary>A text as a surface shows it, by <c>XMIP_TEXT_*</c>.</summary>
    public const string TextEntrypoint = "xmip_text_v1";

    /// <summary>Who acts: the name stated, else the user.</summary>
    public const string WhoEntrypoint = "xmip_who_v1";

    /// <summary>The sentence a validation's verdict says.</summary>
    public const string ValidatedEntrypoint = "xmip_validated_v1";

    /// <summary>A run's line, and what it started each node with.</summary>
    public const string RunSaidEntrypoint = "xmip_run_said_v1";

    /// <summary>A node's declaration as a surface says it.</summary>
    public const string CapabilitySaidEntrypoint = "xmip_capability_said_v1";

    /// <summary>A cluster as every surface shows it, and its tooltip.</summary>
    public const string ClusterSaidEntrypoint = "xmip_cluster_said_v1";

    /// <summary>A noun's list, chosen and ordered as a query asks.</summary>
    public const string ListQueryEntrypoint = "xmip_list_query_v1";

    /// <summary>The columns a noun's list sorts by.</summary>
    public const string ListColumnsEntrypoint = "xmip_list_columns_v1";

    /// <summary>A word a row of a noun's list shows, by <c>XMIP_LIST_WORD_*</c>.</summary>
    public const string ListWordsEntrypoint = "xmip_list_words_v1";
}
