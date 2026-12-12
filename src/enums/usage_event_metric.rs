pub struct UsageEventMetric;

#[allow(non_upper_case_globals)]
impl UsageEventMetric {
    pub const AnalyticsEvents: &'static str = "analytics.events";
    pub const AnalyticsPageviews: &'static str = "analytics.pageviews";
    pub const AnalyticsBotsEvents: &'static str = "analytics.bots.events";
    pub const SandboxesCreated: &'static str = "sandboxes.created";
    pub const NetworkRequests: &'static str = "network.requests";
    pub const NetworkInbound: &'static str = "network.inbound";
    pub const NetworkOutbound: &'static str = "network.outbound";
    pub const WebhooksEventsSent: &'static str = "webhooks.events.sent";
    pub const WebhooksEventsFailed: &'static str = "webhooks.events.failed";
    pub const AlertsFired: &'static str = "alerts.fired";
    pub const AlertsResolved: &'static str = "alerts.resolved";
    pub const AuthMethodPhone: &'static str = "auth.method.phone";
    pub const MessagesSent: &'static str = "messages.sent";
    pub const MessagesFailed: &'static str = "messages.failed";
    pub const MessagesSmsSent: &'static str = "messages.sms.sent";
    pub const Executions: &'static str = "executions";
    pub const ExecutionsCompute: &'static str = "executions.compute";
    pub const ExecutionsMbSeconds: &'static str = "executions.mbSeconds";
    pub const FunctionsExecutions: &'static str = "functions.executions";
    pub const SitesExecutions: &'static str = "sites.executions";
    pub const FunctionsExecutionsCompute: &'static str = "functions.executions.compute";
    pub const SitesExecutionsCompute: &'static str = "sites.executions.compute";
    pub const FunctionsExecutionsMbSeconds: &'static str = "functions.executions.mbSeconds";
    pub const SitesExecutionsMbSeconds: &'static str = "sites.executions.mbSeconds";
    pub const Builds: &'static str = "builds";
    pub const BuildsSuccess: &'static str = "builds.success";
    pub const BuildsFailed: &'static str = "builds.failed";
    pub const BuildsCompute: &'static str = "builds.compute";
    pub const BuildsComputeSuccess: &'static str = "builds.compute.success";
    pub const BuildsComputeFailed: &'static str = "builds.compute.failed";
    pub const BuildsMbSeconds: &'static str = "builds.mbSeconds";
    pub const FunctionsBuildsMbSeconds: &'static str = "functions.builds.mbSeconds";
    pub const SitesBuildsMbSeconds: &'static str = "sites.builds.mbSeconds";
    pub const DatabasesOperationsReads: &'static str = "databases.operations.reads";
    pub const DatabasesOperationsWrites: &'static str = "databases.operations.writes";
    pub const DocumentsdbDatabasesOperationsReads: &'static str =
        "documentsdb.databases.operations.reads";
    pub const DocumentsdbDatabasesOperationsWrites: &'static str =
        "documentsdb.databases.operations.writes";
    pub const VectorsdbDatabasesOperationsReads: &'static str =
        "vectorsdb.databases.operations.reads";
    pub const VectorsdbDatabasesOperationsWrites: &'static str =
        "vectorsdb.databases.operations.writes";
    pub const FilesImagesTransformed: &'static str = "files.imagesTransformed";
    pub const AvatarsScreenshotsGenerated: &'static str = "avatars.screenshotsGenerated";
    pub const RealtimeMessagesSent: &'static str = "realtime.messages.sent";
    pub const RealtimeInbound: &'static str = "realtime.inbound";
    pub const RealtimeOutbound: &'static str = "realtime.outbound";
    pub const EmbeddingsText: &'static str = "embeddings.text";
    pub const EmbeddingsTextTotalTokens: &'static str = "embeddings.text.totalTokens";
    pub const EmbeddingsTextTotalDuration: &'static str = "embeddings.text.totalDuration";
    pub const EmbeddingsTextTotalErrors: &'static str = "embeddings.text.totalErrors";
    pub const WafRequestsDenied: &'static str = "waf.requests.denied";
    pub const WafRequestsChallenged: &'static str = "waf.requests.challenged";
    pub const WafRequestsRateLimited: &'static str = "waf.requests.rateLimited";
    pub const WafRequestsRedirected: &'static str = "waf.requests.redirected";
    pub const WafRequestsChallengeSolved: &'static str = "waf.requests.challengeSolved";
    pub const WafChallengeSolveTimeMs: &'static str = "waf.challenge.solveTimeMs";
    pub const AffiliatesClicks: &'static str = "affiliates.clicks";
    pub const AffiliatesSignups: &'static str = "affiliates.signups";
    pub const AffiliatesConversions: &'static str = "affiliates.conversions";
    pub const DedicatedDatabasesInbound: &'static str = "dedicatedDatabases.inbound";
    pub const DedicatedDatabasesOutbound: &'static str = "dedicatedDatabases.outbound";
    pub const DedicatedDatabasesCompute: &'static str = "dedicatedDatabases.compute";
    pub const LogsLines: &'static str = "logs.lines";
    pub const LogsLinesStderr: &'static str = "logs.lines.stderr";
    pub const DeploymentsLogsLines: &'static str = "deployments.logs.lines";
    pub const DeploymentsLogsLinesStderr: &'static str = "deployments.logs.lines.stderr";
    pub const AiRequests: &'static str = "ai.requests";
    pub const AiTokensInput: &'static str = "ai.tokens.input";
    pub const AiTokensInputCached: &'static str = "ai.tokens.input.cached";
    pub const AiTokensOutput: &'static str = "ai.tokens.output";
}
