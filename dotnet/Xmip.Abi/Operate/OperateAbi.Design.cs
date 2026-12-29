namespace Xmip.Abi.Operate;

// Section 10's symbols a designer asks: what is in a design's way, where its
// work runs, its publication, and section 32's lines of a map.
public static partial class OperateAbi
{
    /// <summary>Everything the runtime finds in the way of a cluster's nodes
    /// taking its design: section 10, <c>design::checked</c>.</summary>
    public const string ClusterCheckEntrypoint = "xmip_cluster_check_v1";

    /// <summary>Which nodes run each piece of a cluster's work: section 10,
    /// <c>design::run_where</c>.</summary>
    public const string ClusterRunsEntrypoint = "xmip_cluster_runs_v1";

    /// <summary>Every node's signed slice written, or none while a problem is
    /// left: section 10, <c>design::published</c>.</summary>
    public const string ClusterPublishEntrypoint = "xmip_cluster_publish_v1";

    /// <summary>The lines of a map drawn by the one rule: section 32 in
    /// section 10's text shape.</summary>
    public const string DrawnLinesEntrypoint = "xmip_drawn_lines_v1";
}
